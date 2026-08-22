use flume::Receiver;
use zex_core::Settings;

use crate::app::{ServiceEvent, ServiceHandles};

pub fn spawn_all_services(_settings: Settings) -> (ServiceHandles, Receiver<ServiceEvent>) {
    let (event_tx, event_rx) = flume::unbounded();
    let (recorder_tx, _recorder_rx) = flume::unbounded();

    let lock_tx = event_tx.clone();
    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(_) => return,
        };
        rt.block_on(async {
            let Ok(conn) = zbus::Connection::session().await else {
                return;
            };
            let (tx, rx) = flume::unbounded();
            let Ok(_svc) = zex_services::lockscreen::Lockscreen::connect(conn, tx).await else {
                return;
            };
            while let Ok(ev) = rx.recv_async().await {
                let _ = lock_tx.send(ServiceEvent::Lock(ev));
            }
        });
    });

    let handles = ServiceHandles { recorder_tx };
    (handles, event_rx)
}

/// Subscription that forwards shell events into `Message::ShellEvent`.
/// Real implementation will listen on `iced_wayland_subscriber::shell` once the published crate exposes it; for now keep it as a no-op to stay buildable.
pub fn shell_subscription() -> iced::Subscription<()> {
    iced::Subscription::none()
}
