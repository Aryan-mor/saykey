//! The desktop portals: D-Bus services through which a Wayland desktop lets apps do what Wayland
//! itself does not allow, after asking the user.

pub mod remote;
pub mod shortcut;

use std::future::Future;
use std::sync::OnceLock;
use std::sync::mpsc::sync_channel;
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};

use super::{desktop_entry, os_err};
use crate::types::PlatformError;

/// How long the desktop may take to answer something that needs no user.
const REPLY: Duration = Duration::from_secs(3);

fn runtime() -> Result<&'static Runtime, PlatformError> {
    static RUNTIME: OnceLock<Option<Runtime>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            let runtime = Builder::new_multi_thread()
                .worker_threads(1)
                .thread_name("saykey-portal")
                .enable_all()
                .build()
                .map_err(|e| log::error!("the portal thread did not start: {e}"))
                .ok()?;
            runtime.spawn(register());
            Some(runtime)
        })
        .as_ref()
        .ok_or(PlatformError::Unsupported("the portal thread did not start"))
}

/// Tells the portal who we are, so its dialogs name Saykey and it remembers the answers.
async fn register() {
    static ONCE: tokio::sync::OnceCell<()> = tokio::sync::OnceCell::const_new();
    ONCE.get_or_init(|| async {
        if let Err(e) = desktop_entry::ensure() {
            log::warn!("the desktop entry was not written: {e}");
        }
        let registered = match ashpd::AppID::try_from(desktop_entry::APP_ID) {
            Ok(id) => ashpd::register_host_app(id).await.map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        if let Err(e) = registered {
            log::warn!("the portal does not know Saykey: {e}");
        }
    })
    .await;
}

/// Runs `work` on the portal thread and waits for it, from any thread.
fn wait<T: Send + 'static>(
    work: impl Future<Output = Result<T, ashpd::Error>> + Send + 'static,
) -> Result<T, PlatformError> {
    let (tx, rx) = sync_channel(1);
    runtime()?.spawn(async move {
        let _ = tx.send(work.await);
    });
    rx.recv_timeout(REPLY).map_err(os_err)?.map_err(os_err)
}
