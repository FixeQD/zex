use flume::Sender;

use crate::app::IpcRequest;
use zex_launcher::ipc::{Answer, Bridge, Request};

fn to_ipc(req: &Request) -> Option<IpcRequest> {
    match req {
        Request::OpenWindow(n) => Some(IpcRequest::OpenWindow(n.clone())),
        Request::ToggleWindow(n) => Some(IpcRequest::ToggleWindow(n.clone())),
        Request::CloseWindow(n) => Some(IpcRequest::CloseWindow(n.clone())),
        Request::Run(n) => Some(IpcRequest::RunCommand(n.clone())),
        Request::Quit => Some(IpcRequest::Quit),
        Request::Reload => Some(IpcRequest::Reload),
        Request::Show(_) => Some(IpcRequest::OpenWindow("launcher".into())),
        Request::Hide => Some(IpcRequest::CloseWindow("launcher".into())),
        Request::Toggle(_) => Some(IpcRequest::ToggleWindow("launcher".into())),
        Request::Query { .. } => None,
    }
}

fn answer_for(req: &Request) -> Answer {
    match req {
        Request::OpenWindow(n) => Answer::WindowResult(format!("opened {n}")),
        Request::ToggleWindow(n) => Answer::WindowResult(format!("toggled {n}")),
        Request::CloseWindow(n) => Answer::WindowResult(format!("closed {n}")),
        Request::Query { .. } => Answer::Hits(vec![]),
        _ => Answer::Done,
    }
}

pub fn spawn(ipc_tx: Sender<IpcRequest>) {
    crate::services::runtime::spawn("zex-ipc", async move {
        let (queue_tx, queue_rx) = flume::unbounded();
        let _bridge = match Bridge::start(queue_tx).await {
            Ok(b) => {
                tracing::info!(path = %b.path().display(), "control socket: listening");
                b
            }
            Err(e) => {
                tracing::error!(error = %e, "control socket: failed to start");
                return;
            }
        };
        while let Ok(demand) = queue_rx.recv_async().await {
            let req = demand.request;
            let reply = demand.reply;
            if let Some(ipc) = to_ipc(&req) {
                let _ = ipc_tx.send(ipc);
            }
            let ans = answer_for(&req);
            if reply.send(ans).is_err() {
                tracing::warn!(?req, "control socket: client hung up");
            }
        }
    });
}
