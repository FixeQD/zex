use std::time::Duration;

use flume::Sender;
use zex_core::Settings;
use zex_services::recorder::{IndicatorMode, Recorder, RecorderCmd, RecorderEvent};

use crate::app::ServiceEvent;

pub fn spawn(settings: &Settings, event_tx: Sender<ServiceEvent>) -> Sender<RecorderCmd> {
    let (init_tx, init_rx) = flume::bounded(1);
    let settings = settings.clone();
    std::thread::Builder::new()
        .name("zex-recorder".into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    tracing::error!(error = %e, "recorder: failed to build runtime");
                    return;
                }
            };
            rt.block_on(async move {
                let (ev_tx, ev_rx) = flume::unbounded::<RecorderEvent>();
                let recorder = match Recorder::new(ev_tx) {
                    Ok(r) => r,
                    Err(e) => {
                        tracing::error!(error = %e, "recorder: init failed");
                        return;
                    }
                };
                let (cmd_tx, cmd_rx) = flume::unbounded::<RecorderCmd>();
                let mode = if settings.services.recorder.record_audio {
                    IndicatorMode::Recording
                } else {
                    IndicatorMode::Always
                };
                let _ = init_tx.send(cmd_tx.clone());
                let event_tx_clone = event_tx.clone();
                tokio::spawn(async move {
                    while let Ok(ev) = ev_rx.recv_async().await {
                        let _ = event_tx_clone.send(ServiceEvent::Recorder(ev));
                    }
                });
                let _ = cmd_tx.send(RecorderCmd::SetIndicatorMode(mode));
                recorder.run(cmd_rx).await;
            });
        })
        .expect("spawn recorder thread");
    init_rx
        .recv_timeout(Duration::from_secs(2))
        .unwrap_or_else(|_| {
            tracing::error!("recorder: init timeout");
            let (tx, _) = flume::unbounded();
            tx
        })
}
