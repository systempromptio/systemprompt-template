//! The app update an instance serves a build below its floor.
//!
//! The probe
//! reads the instance's apps section, so the gate names a build too old for
//! the instance before any credential; Get the update asks the instance's
//! harness feed for its build, downloads it against the manifest's size and
//! SHA-256 and hands it to the installer, and the app quits so the
//! installer can replace it and start the new build.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use systemprompt_client::SystempromptClient;
use systemprompt_models::bridge::clients::{DiscoveryClients, desktop_feed_platform};
use systemprompt_models::devices::DevicePlatform;
use systemprompt_update::{
    AfterInstall, Anonymous, Cancel, DownloadProgress, UpdateError, UpdateTarget, Watch, check,
    download_verified, install, platform_slug, relaunch,
};

use super::run::{BINARY, UPDATES_DIR};
use crate::live::Event;
use crate::live::runner::ServiceLink;

pub const RUNNING: &str = env!("CARGO_PKG_VERSION");

// Why: the app named in the updater's own messages.
pub(in crate::live) const APP: &str = "the app";

#[must_use]
pub fn platform() -> Option<DevicePlatform> {
    platform_slug().and_then(desktop_feed_platform)
}

// Why: an instance with no discovery document declares no apps, so it
// states no floor and the probe's own result decides the step.
pub(in crate::live) async fn clients(address: &str) -> DiscoveryClients {
    let Ok(client) = SystempromptClient::new(address) else {
        return DiscoveryClients::default();
    };
    client
        .get_bridge_discovery()
        .await
        .map_or_else(|_| DiscoveryClients::default(), |document| document.clients)
}

pub(in crate::live) async fn run(link: &'static ServiceLink, address: String) -> Event {
    Event::FloorUpdated(update(link, &address).await.map_err(Arc::new))
}

// Why: the app has no session while it is below the floor, so the feed is
// read anonymously; the instance serves a platform its discovery offers.
async fn update(link: &'static ServiceLink, address: &str) -> Result<(), UpdateError> {
    let services = &link.services;
    let target = UpdateTarget::harness(
        RUNNING,
        address,
        None,
        services.paths.cache.join(UPDATES_DIR),
        BINARY,
    )?;
    let http = services.http.reqwest();
    let (status, manifest) = check(http, &target, &Anonymous, None, true).await?;
    tracing::info!(?status, version = %manifest.version, "update: the feed answered");
    // Why: a report per received chunk would wake the window per chunk; only
    // a change of the whole percent is posted.
    let shown = AtomicU8::new(u8::MAX);
    let on_progress = |progress: DownloadProgress| {
        let percent = progress.percent();
        if shown.swap(percent, Ordering::Relaxed) != percent {
            link.post(Event::FloorUpdateProgress(percent));
        }
    };
    let cancel = Cancel::new();
    let artifact = download_verified(
        http,
        &target,
        &Anonymous,
        &manifest,
        Watch {
            cancel: &cancel,
            on_progress: &on_progress,
        },
    )
    .await?;
    match install::install(&target, &artifact)? {
        AfterInstall::QuitForInstaller { installer } => {
            tracing::info!(installer = %installer.display(), "update: the installer has it");
        },
        AfterInstall::Relaunch { exe } => relaunch(&exe)?,
    }
    Ok(())
}
