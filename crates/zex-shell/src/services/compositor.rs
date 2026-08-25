use std::sync::Arc;

use flume::Sender;
use zex_services::compositor::{Compositor, CompositorEvent};

use crate::app::ServiceEvent;

pub fn spawn(event_tx: Sender<ServiceEvent>) -> Option<Arc<dyn Compositor>> {
    let comp = zex_services::compositor::detect_compositor()?;
    let comp: Arc<dyn Compositor> = Arc::from(comp);
    let rx = comp.events();
    let tx = event_tx.clone();
    std::thread::Builder::new()
        .name("zex-compositor-events".into())
        .spawn(move || {
            while let Ok(ev) = rx.recv() {
                let _ = tx.send(ServiceEvent::Compositor(ev));
            }
        })
        .ok();
    Some(comp)
}

pub fn fetch_all(
    comp: &dyn Compositor,
) -> (
    Vec<zex_services::compositor::WorkspaceInfo>,
    Vec<zex_services::compositor::WindowInfo>,
    Option<zex_services::compositor::WindowInfo>,
) {
    let workspaces = comp.workspaces().unwrap_or_default();
    let windows = comp.windows().unwrap_or_default();
    let active = comp.active_window().unwrap_or(None);
    (workspaces, windows, active)
}
