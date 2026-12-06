//! The tokio side of the update: each effect carried out with core's
//! `systemprompt-update` against the harness feed of the signed-in instance (or
//! the feed `SYSTEMPROMPT_HARNESS_UPDATE_FEED` names),
//!
//! authenticated with the instance session's bearer, and its outcome posted to
//! the window.
//!
//! A download reports its progress as it goes, once per whole percent.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use systemprompt_device::client::Freshness;
use systemprompt_update::{
    Anonymous, BearerAuth, FeedAuth, ReleaseManifest, UpdateError, UpdateStatus, UpdateTarget,
    Watch, check, download_verified, install, staged,
};

use super::super::Event;
use super::super::runner::ServiceLink;
use super::marker::{Pending, keep_pending};
use super::policy::{FEED_VAR, feed_channel};
use super::{Checked, Disabled, Failure, UpdateEffect, UpdateEvent};

// Why: the name the release's program file has in every package.
pub(super) const BINARY: &str = "harness";
pub(super) const UPDATES_DIR: &str = "updates";
const TOKEN_MARGIN: Duration = Duration::from_secs(60);

fn post(link: &'static ServiceLink, event: UpdateEvent) {
    link.post(Event::Update(event));
}

#[must_use]
pub fn failure(error: &UpdateError, app: &str) -> Failure {
    match error {
        UpdateError::Cancelled => Failure::Cancelled,
        UpdateError::UnsupportedPlatform => Failure::Off(Disabled::Unsupported),
        // Why: the feed's one answer for a product it does not publish.
        UpdateError::FeedStatus { status } if *status == reqwest::StatusCode::NOT_FOUND => {
            Failure::Off(Disabled::NotPublished)
        },
        other => Failure::Message(other.user_message(app)),
    }
}

struct Feed {
    target: UpdateTarget,
    auth: Box<dyn FeedAuth>,
}

async fn feed(link: &'static ServiceLink) -> Result<Feed, Failure> {
    let identity = systemprompt_harness_brand::identity();
    let accounts = &link.services.accounts;
    // Why: discard-ok: no override leaves the signed-in instance's feed.
    let base = std::env::var(FEED_VAR).ok();
    let account = accounts.active_id();
    let base = match (base, account.as_ref()) {
        (Some(base), _) => base,
        (None, Some(_)) => accounts
            .snapshot()
            .active_account()
            .map(|a| a.url.clone())
            .ok_or(Failure::Off(Disabled::SignedOut))?,
        (None, None) => return Err(Failure::Off(Disabled::SignedOut)),
    };
    let auth: Box<dyn FeedAuth> = match account {
        Some(account) => {
            let jwt = accounts
                .credentials(&account)
                .jwt(Freshness::ValidFor(TOKEN_MARGIN))
                .await
                .map_err(|e| Failure::shown(&e))?;
            Box::new(BearerAuth::new(jwt.expose()))
        },
        None => Box::new(Anonymous),
    };
    let target = UpdateTarget::harness(
        identity.version(),
        &base,
        feed_channel(identity.channel()),
        link.services.paths.cache.join(UPDATES_DIR),
        BINARY,
    )
    .map_err(|e| failure(&e, identity.display_name()))?;
    Ok(Feed { target, auth })
}

fn http() -> Result<reqwest::Client, Failure> {
    let identity = systemprompt_harness_brand::identity();
    reqwest::Client::builder()
        .user_agent(format!("{BINARY}/{}", identity.version()))
        .build()
        .map_err(|e| Failure::shown(&e))
}

// Why: a download verified on an earlier run is still on disk under the
// release's name; it is ready again only if it still hashes to the digest
// the feed advertises.
#[must_use]
pub fn verified_on_disk(target: &UpdateTarget, manifest: &ReleaseManifest) -> Option<PathBuf> {
    let path = target.artifact_path(&manifest.version);
    let digest = staged::hash_program(&path).ok()?;
    digest
        .eq_ignore_ascii_case(&manifest.sha256)
        .then_some(path)
}

pub async fn checked(
    http: &reqwest::Client,
    target: &UpdateTarget,
    auth: &dyn FeedAuth,
    fresh: bool,
) -> Result<Checked, UpdateError> {
    let (status, manifest) = check(http, target, auth, None, fresh).await?;
    let staged = matches!(status, UpdateStatus::Available { .. })
        .then(|| verified_on_disk(target, &manifest))
        .flatten();
    Ok(Checked {
        status,
        manifest,
        staged,
    })
}

async fn run_check(link: &'static ServiceLink, fresh: bool) -> Result<Checked, Failure> {
    let app = systemprompt_harness_brand::identity().display_name();
    let Feed { target, auth } = feed(link).await?;
    checked(&http()?, &target, auth.as_ref(), fresh)
        .await
        .map_err(|e| failure(&e, app))
}

async fn run_download(
    link: &'static ServiceLink,
    manifest: &ReleaseManifest,
    cancel: &systemprompt_update::Cancel,
) -> Result<PathBuf, Failure> {
    let app = systemprompt_harness_brand::identity().display_name();
    let Feed { target, auth } = feed(link).await?;
    let last = AtomicU8::new(0);
    let report = move |progress: systemprompt_update::DownloadProgress| {
        if last.swap(progress.percent(), Ordering::Relaxed) != progress.percent() {
            post(link, UpdateEvent::Progress(progress));
        }
    };
    let watch = Watch {
        cancel,
        on_progress: &report,
    };
    download_verified(&http()?, &target, auth.as_ref(), manifest, watch)
        .await
        .map_err(|e| failure(&e, app))
}

// Why: the installer hands off and the app quits for it; a replaced
// install starts the new build first, then the app quits.
fn run_install(
    link: &'static ServiceLink,
    artifact: &std::path::Path,
    manifest: &ReleaseManifest,
) -> Result<(), Failure> {
    let identity = systemprompt_harness_brand::identity();
    let pending = Pending {
        version: manifest.version.clone(),
        notes: manifest.notes.clone(),
    };
    if let Err(error) = keep_pending(&link.services.paths.root, &pending) {
        tracing::warn!(%error, "the release notes could not be kept for the next launch");
    }
    let target = UpdateTarget::harness(
        identity.version(),
        "",
        feed_channel(identity.channel()),
        link.services.paths.cache.join(UPDATES_DIR),
        BINARY,
    )
    .map_err(|e| failure(&e, identity.display_name()))?;
    match install::install(&target, artifact) {
        Ok(install::AfterInstall::QuitForInstaller { .. }) => Ok(()),
        Ok(install::AfterInstall::Relaunch { exe }) => install::relaunch(&exe),
        Err(error) => Err(error),
    }
    .map_err(|e| failure(&e, identity.display_name()))
}

pub fn run(link: &'static ServiceLink, effect: UpdateEffect) {
    match effect {
        UpdateEffect::Wake { round, after } => {
            link.follow_task("update wake", async move {
                tokio::time::sleep(after).await;
                post(link, UpdateEvent::Due(round));
            });
        },
        UpdateEffect::Check { fresh } => {
            link.spawn_task("update check", async move {
                post(link, UpdateEvent::Checked(run_check(link, fresh).await));
            });
        },
        UpdateEffect::Download { manifest, cancel } => {
            link.spawn_task("update download", async move {
                let result = run_download(link, &manifest, &cancel).await;
                post(link, UpdateEvent::Downloaded(result));
            });
        },
        UpdateEffect::Cancel(cancel) => cancel.cancel(),
        UpdateEffect::Remind { round, after } => {
            link.follow_task("update remind", async move {
                tokio::time::sleep(after).await;
                post(link, UpdateEvent::Remind(round));
            });
        },
        UpdateEffect::Hide => link.handle.hide(),
        UpdateEffect::Install { artifact, manifest } => {
            link.spawn_task("update install", async move {
                let result =
                    tokio::task::spawn_blocking(move || run_install(link, &artifact, &manifest))
                        .await
                        .unwrap_or_else(|e| Err(Failure::Message(e.to_string())));
                post(link, UpdateEvent::Installed(result));
            });
        },
        UpdateEffect::OpenNotes(url) => {
            if let Err(error) = open::that_detached(&url) {
                tracing::warn!(%error, "the release notes could not be opened");
            }
        },
    }
}

pub fn start(link: &'static ServiceLink) {
    let root = link.services.paths.root.clone();
    let id_file = super::install_id::path(&root);
    link.spawn_task("install id", async move {
        let id =
            tokio::task::spawn_blocking(move || super::install_id::load_or_make(&id_file)).await;
        match id {
            Ok(Ok(id)) => post(link, UpdateEvent::InstallId(id)),
            Ok(Err(error)) => tracing::warn!(%error, "the install id was not kept"),
            Err(error) => tracing::warn!(%error, "the install id was not read"),
        }
    });
    let running = systemprompt_harness_brand::identity().version().to_owned();
    link.spawn_task("update marker", async move {
        let marker = tokio::task::spawn_blocking(move || super::marker::take(&root, &running))
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "the update marker was not read");
                None
            });
        post(link, UpdateEvent::Marker(marker));
    });
}
