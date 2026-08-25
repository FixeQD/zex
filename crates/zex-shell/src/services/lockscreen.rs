use flume::Sender;

use crate::app::ServiceEvent;

pub fn spawn(event_tx: Sender<ServiceEvent>) {
    crate::services::runtime::spawn("zex-lockscreen", async move {
        let conn = match zbus::Connection::session().await {
            Ok(c) => c,
            Err(e) => {
                tracing::error!(error = %e, "lockscreen: session bus unavailable");
                return;
            }
        };
        let (tx, rx) = flume::unbounded();
        let _svc = match zex_services::lockscreen::Lockscreen::connect(conn, tx).await {
            Ok(s) => s,
            Err(e) => {
                tracing::error!(error = %e, "lockscreen: connect failed");
                return;
            }
        };
        while let Ok(ev) = rx.recv_async().await {
            if event_tx.send(ServiceEvent::Lock(ev)).is_err() {
                break;
            }
        }
    });
}
