//! The live tour's one reading: the services started on a data root as the
//! window starts them, what they report gathered into an [`Observed`], and
//! the services stopped again.

use std::path::{Path, PathBuf};
use std::time::Duration;

use systemprompt_device::view::SyncStatus;
use systemprompt_ui_desktop::live::launch::start_runtime;
use systemprompt_ui_desktop::live::listing::{discover, list};
use systemprompt_ui_desktop::live::paths::LivePaths;
use systemprompt_ui_desktop::live::services::Services;

use super::Observed;

const TOUR_RUNTIME_THREAD: &str = "harness-tour-runtime";
const SYNC_WAIT: Duration = Duration::from_secs(30);
const RUNTIME_DRAIN: Duration = Duration::from_secs(2);
const PROJECT_DIR: &str = "project";
pub(super) const NOT_SIGNED_IN: &str = "the data root has no signed-in account: sign one in first with \
    `harness login --stdin --instance <url> --data-root <dir>`";

// Why: core's reqwest needs a process-wide rustls provider before the first
// client is built, as the window's platform layer installs it.
fn install_tls() {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        // Why: discard-ok: an error says another thread installed one first.
        let _installed = rustls::crypto::ring::default_provider().install_default();
    }
}

// Why: Starts the live services on `data_root`, reads what they report and
// stops them.
pub fn observe(data_root: &Path) -> Result<Observed, String> {
    install_tls();
    let identity = systemprompt_harness_brand::identity();
    let runtime = start_runtime(TOUR_RUNTIME_THREAD).map_err(|e| e.to_string())?;
    let home = dirs::home_dir().unwrap_or_else(|| data_root.to_path_buf());
    let paths = LivePaths::under(data_root.to_path_buf(), home);
    let services = {
        let _entered = runtime.enter();
        Services::start(identity, paths).map_err(|e| e.to_string())?
    };
    let project = data_root.join(PROJECT_DIR);
    let default_instance = identity.default_instance().map(str::to_owned);
    let read = match std::fs::create_dir_all(&project) {
        Ok(()) => runtime.block_on(read(&services, project, default_instance)),
        Err(e) => Err(format!(
            "the project {} could not be created: {e}",
            project.display()
        )),
    };
    runtime.block_on(services.shutdown());
    runtime.shutdown_timeout(RUNTIME_DRAIN);
    read
}

async fn read(
    s: &Services,
    project: PathBuf,
    default_instance: Option<String>,
) -> Result<Observed, String> {
    let accounts = s.accounts.snapshot();
    if accounts.needs_sign_in() {
        return Err(NOT_SIGNED_IN.to_owned());
    }
    let address = accounts
        .accounts
        .iter()
        .find(|a| Some(&a.id) == accounts.active.as_ref())
        .map(|a| a.url.clone())
        .ok_or_else(|| NOT_SIGNED_IN.to_owned())?;
    let sync = synced(s).await;
    let enabled = {
        let feed = s.enablement.subscribe();
        let current = feed.borrow();
        current
            .as_ref()
            .map(|set| set.iter().map(|id| id.as_str().to_owned()).collect())
    };
    let offer = discover(s, &address).await;
    let mut listed = list(s, &project).await?;
    let session = if let Some(first) = listed.roots.first() {
        first.clone()
    } else {
        let created = s.engine.create(&project).await.map_err(|e| e.to_string())?;
        listed = list(s, &project).await?;
        created
    };
    Ok(Observed {
        accounts,
        default_instance,
        project,
        sync: Some(sync),
        enabled,
        offer,
        listed,
        models: s.engine.models(),
        session,
    })
}

// Why: the instance's models and servers arrive with the first sync, so the
// reading waits for it, at most SYNC_WAIT.
async fn synced(s: &Services) -> SyncStatus {
    let mut feed = s.sync.subscribe();
    s.sync.sync_now();
    let done = async {
        loop {
            if matches!(*feed.borrow_and_update(), SyncStatus::Synced { .. }) {
                break;
            }
            if feed.changed().await.is_err() {
                break;
            }
        }
    };
    // Why: discard-ok: a sync still running at the deadline leaves the
    // scenes as the window draws them before it ends.
    let _waited = tokio::time::timeout(SYNC_WAIT, done).await;
    feed.borrow().clone()
}
