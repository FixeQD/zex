pub mod compositor;
pub mod ipc;
pub mod lockscreen;
pub mod recorder;
pub mod runtime;
pub mod shell;

use flume::Receiver;
use zex_core::Settings;

use crate::app::{IpcRequest, ServiceEvent, ServiceHandles};

pub fn spawn_all_services(
    settings: Settings,
) -> (ServiceHandles, Receiver<ServiceEvent>, Receiver<IpcRequest>) {
    let (event_tx, event_rx) = flume::unbounded();
    let (ipc_tx, ipc_rx) = flume::unbounded();
    let recorder_tx = recorder::spawn(&settings, event_tx.clone());
    lockscreen::spawn(event_tx.clone());
    ipc::spawn(ipc_tx);
    let comp = compositor::spawn(event_tx.clone());
    let handles = ServiceHandles {
        recorder_tx,
        compositor: comp,
    };
    let _ = &settings;
    (handles, event_rx, ipc_rx)
}
