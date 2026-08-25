use std::future::Future;

pub fn spawn<F>(name: &'static str, fut: F)
where
    F: Future<Output = ()> + Send + 'static,
{
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    tracing::error!(error = %e, service = name, "failed to build tokio runtime");
                    return;
                }
            };
            rt.block_on(fut);
        })
        .expect("spawn service thread");
}
