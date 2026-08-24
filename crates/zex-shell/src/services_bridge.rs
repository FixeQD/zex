use flume::Receiver;
use zex_core::Settings;

use crate::app::{ServiceEvent, ServiceHandles};

pub fn spawn_all_services(_settings: Settings) -> (ServiceHandles, Receiver<ServiceEvent>) {
    let (event_tx, event_rx) = flume::unbounded();
    let (recorder_tx, _recorder_rx) = flume::unbounded();

    let lock_tx = event_tx.clone();
    std::thread::spawn(move || {
        tracing::debug!("lockscreen service: starting runtime");
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                tracing::error!(error = %e, "lockscreen service: failed to build tokio runtime, service disabled");
                return;
            }
        };
        rt.block_on(async {
            let conn = match zbus::Connection::session().await {
                Ok(conn) => conn,
                Err(e) => {
                    tracing::error!(error = %e, "lockscreen service: session bus unavailable, service disabled");
                    return;
                }
            };
            let (tx, rx) = flume::unbounded();
            let _svc = match zex_services::lockscreen::Lockscreen::connect(conn, tx).await {
                Ok(svc) => {
                    tracing::info!("lockscreen service: connected to org.zex.Lock");
                    svc
                }
                Err(e) => {
                    tracing::error!(error = %e, "lockscreen service: failed to connect, service disabled");
                    return;
                }
            };
            while let Ok(ev) = rx.recv_async().await {
                if lock_tx.send(ServiceEvent::Lock(ev)).is_err() {
                    tracing::warn!("lockscreen service: event channel closed, stopping");
                    break;
                }
            }
        });
    });

    // TODO: route Demand into app::Message::IpcRequest so zexctl can drive the running shell
    // For now every request just gets an unconditional Done reply
    std::thread::spawn(move || {
        tracing::debug!("control socket: starting runtime");
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                tracing::error!(error = %e, "control socket: failed to build tokio runtime, zexctl will not work");
                return;
            }
        };
        rt.block_on(async {
            let (queue_tx, queue_rx) = flume::unbounded();
            let _bridge = match zex_launcher::ipc::Bridge::start(queue_tx).await {
                Ok(bridge) => {
                    tracing::info!(path = %bridge.path().display(), "control socket: listening");
                    bridge
                }
                Err(e) => {
                    tracing::error!(error = %e, "control socket: failed to start, zexctl will not work");
                    return;
                }
            };
            while let Ok(demand) = queue_rx.recv_async().await {
                let zex_launcher::ipc::Demand { request, reply } = demand;
                tracing::debug!(?request, "control socket: received request (not wired to shell state yet)");
                if reply.send(zex_launcher::ipc::Answer::Done).is_err() {
                    tracing::warn!(?request, "control socket: client hung up before reply was sent");
                }
            }
            tracing::warn!("control socket: request queue closed, no longer accepting commands");
        });
    });

    let handles = ServiceHandles { recorder_tx };
    (handles, event_rx)
}

/// TODO: Subscription that forwards shell events into `Message::ShellEvent`.
/// Real implementation will listen on `iced_wayland_subscriber::shell` once the published crate exposes it; for now keep it as a no-op to stay buildable
pub fn shell_subscription() -> iced::Subscription<()> {
    iced::Subscription::none()
}
