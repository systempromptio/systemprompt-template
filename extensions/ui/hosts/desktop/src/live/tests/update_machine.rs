//! The updater's machine, driven by events alone: the first check armed at
//! sign-in and the ten-minute round after it, what a check finds with the
//! automatic download on and off, the download's progress and its verified
//! end, a download kept from an earlier run, a cancel, each failure going
//! back to the phase it started from, the install's hand-off, and a build
//! that cannot update itself doing nothing.

use std::path::PathBuf;

use systemprompt_device::view::AccountStatus;
use systemprompt_update::{DownloadProgress, ReleaseManifest, UpdatePhase, UpdateStatus};

use super::super::update::{
    CHECK_EVERY, Checked, Disabled, FIRST_CHECK, Failure, SavedUpdate, UpdateEffect, UpdateEvent,
    UpdatePolicy,
};
use super::super::{Effect, Event, LiveApp, Prefs, Start};
use super::account;

pub(super) const RUNNING: &str = "0.87.0";
pub(super) const NEWER: &str = "0.87.1";

pub(super) fn policy() -> UpdatePolicy {
    UpdatePolicy {
        version: RUNNING.to_owned(),
        channel: "internal",
        off: None,
    }
}

pub(super) fn app_with(saved: SavedUpdate, update: UpdatePolicy) -> LiveApp {
    LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project: Some("/work/acme".into()),
        prefs: Prefs {
            update: saved,
            ..Prefs::default()
        },
        update,
        ..Start::default()
    })
}

pub(super) fn enabled() -> LiveApp {
    let mut app = app_with(SavedUpdate::default(), policy());
    app.take_effects();
    app
}

pub(super) fn manifest(notes: Option<&str>) -> ReleaseManifest {
    ReleaseManifest {
        version: NEWER.to_owned(),
        sha256: "ab".repeat(32),
        size: 2048,
        notes_url: None,
        notes: notes.map(str::to_owned),
        rollout: None,
    }
}

pub(super) fn found(staged: Option<PathBuf>) -> Event {
    Event::Update(UpdateEvent::Checked(Ok(Checked {
        status: UpdateStatus::Available {
            version: NEWER.to_owned(),
            notes_url: None,
        },
        manifest: manifest(Some("## Fixes\n- faster start")),
        staged,
    })))
}

pub(super) fn current() -> Event {
    Event::Update(UpdateEvent::Checked(Ok(Checked {
        status: UpdateStatus::Current {
            version: RUNNING.to_owned(),
        },
        manifest: ReleaseManifest {
            version: RUNNING.to_owned(),
            ..manifest(None)
        },
        staged: None,
    })))
}

pub(super) fn update_effects(app: &mut LiveApp) -> Vec<UpdateEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Update(effect) => Some(effect),
            _ => None,
        })
        .collect()
}

// Why: a check as the timer starts it, its effects drained.
pub(super) fn checking(app: &mut LiveApp) {
    let round = app.update.round;
    app.on(Event::Update(UpdateEvent::Due(round)));
    app.take_effects();
}

pub(super) fn ready() -> LiveApp {
    let mut app = enabled();
    checking(&mut app);
    app.on(found(None));
    app.on(Event::Update(UpdateEvent::Downloaded(Ok(PathBuf::from(
        "/cache/updates/update-0.87.1",
    )))));
    app.take_effects();
    app
}

#[test]
fn a_signed_in_launch_arms_the_first_check_and_each_round_arms_the_next() {
    let mut app = app_with(SavedUpdate::default(), policy());
    let armed = update_effects(&mut app);
    assert!(matches!(
        armed[..],
        [UpdateEffect::Wake { round: 1, after }] if after == FIRST_CHECK
    ));
    app.on(Event::Update(UpdateEvent::Due(1)));
    assert_eq!(app.update.phase, UpdatePhase::Checking);
    let effects = update_effects(&mut app);
    assert!(matches!(effects[0], UpdateEffect::Check { fresh: false }));
    assert!(matches!(
        effects[1],
        UpdateEffect::Wake { round: 2, after } if after == CHECK_EVERY
    ));
    app.on(Event::Update(UpdateEvent::Due(1)));
    assert!(
        update_effects(&mut app).is_empty(),
        "a stale round does nothing"
    );
}

#[test]
fn a_found_update_downloads_by_itself_and_ends_ready() {
    let mut app = enabled();
    checking(&mut app);
    app.on(found(None));
    assert!(matches!(
        &app.update.phase,
        UpdatePhase::Downloading { version, received: 0, total: 2048 } if version == NEWER
    ));
    let effects = update_effects(&mut app);
    assert!(
        matches!(&effects[..], [UpdateEffect::Download { manifest, .. }] if manifest.version == NEWER)
    );
    app.on(Event::Update(UpdateEvent::Progress(DownloadProgress {
        received: 1024,
        total: 2048,
    })));
    assert_eq!(app.update.phase.percent(), Some(50));
    let artifact = PathBuf::from("/cache/updates/update-0.87.1");
    app.on(Event::Update(UpdateEvent::Downloaded(Ok(artifact.clone()))));
    assert_eq!(
        app.update.phase,
        UpdatePhase::Ready {
            version: NEWER.to_owned()
        }
    );
    assert_eq!(app.update.staged, Some(artifact));
    assert!(app.update.cancel.is_none());
}

#[test]
fn with_the_automatic_download_off_a_found_update_waits_as_available() {
    let saved = SavedUpdate {
        auto_download: false,
        ..SavedUpdate::default()
    };
    let mut app = app_with(saved, policy());
    app.take_effects();
    checking(&mut app);
    app.on(found(None));
    assert!(app.update.phase.can_install(), "{:?}", app.update.phase);
    assert_eq!(update_effects(&mut app).len(), 0);
}

#[test]
fn a_download_verified_on_an_earlier_run_is_ready_at_once() {
    let mut app = enabled();
    checking(&mut app);
    app.on(found(Some(PathBuf::from("/cache/updates/update-0.87.1"))));
    assert!(app.update.phase.can_restart());
    assert!(
        update_effects(&mut app).is_empty(),
        "nothing is downloaded again"
    );
}

#[test]
fn a_cancelled_download_goes_back_to_available_without_a_cause() {
    let mut app = enabled();
    checking(&mut app);
    app.on(found(None));
    app.take_effects();
    app.on(Event::Update(UpdateEvent::Downloaded(Err(
        Failure::Cancelled,
    ))));
    assert!(app.update.phase.can_install());
    assert_eq!(app.update.error, None);
}

fn failed<T>(cause: &str) -> Result<T, Failure> {
    Err(Failure::Message(cause.to_owned()))
}

#[test]
fn each_failure_returns_to_the_phase_it_started_from_with_its_cause() {
    let mut app = enabled();
    checking(&mut app);
    app.on(Event::Update(UpdateEvent::Checked(failed("offline"))));
    assert_eq!(
        app.update.phase,
        UpdatePhase::Failed {
            message: "offline".to_owned()
        },
        "a first check that fails has no good phase to go back to"
    );
    checking(&mut app);
    app.on(current());
    assert!(matches!(app.update.phase, UpdatePhase::UpToDate { .. }));
    assert_eq!(app.update.error, None);
    checking(&mut app);
    app.on(Event::Update(UpdateEvent::Checked(failed("timed out"))));
    assert!(matches!(app.update.phase, UpdatePhase::UpToDate { .. }));
    assert_eq!(app.update.error.as_deref(), Some("timed out"));
    checking(&mut app);
    app.on(found(None));
    app.take_effects();
    app.on(Event::Update(UpdateEvent::Downloaded(failed("digest"))));
    assert!(app.update.phase.can_install());
    assert_eq!(app.update.error.as_deref(), Some("digest"));
}

#[test]
fn an_install_hands_off_by_quitting_and_a_failed_one_stays_ready() {
    let mut app = ready();
    super::super::intents::frame(
        &mut app,
        systemprompt_ui_views::frame::FrameIntent::UpdateRestart,
    );
    app.take_effects();
    app.on(Event::Update(UpdateEvent::Installed(Err(
        Failure::Message("locked".to_owned()),
    ))));
    assert!(app.update.phase.can_restart());
    assert_eq!(app.update.error.as_deref(), Some("locked"));
    app.on(Event::Update(UpdateEvent::Installed(Ok(()))));
    assert!(app.take_effects().iter().any(|e| matches!(e, Effect::Quit)));
}

#[test]
fn a_build_that_cannot_update_itself_never_checks() {
    let mut app = app_with(SavedUpdate::default(), UpdatePolicy::default());
    assert_eq!(app.update.phase, UpdatePhase::Disabled);
    assert!(update_effects(&mut app).is_empty(), "no check is armed");
    super::super::intents::frame(
        &mut app,
        systemprompt_ui_views::frame::FrameIntent::CheckForUpdates,
    );
    assert_eq!(update_effects(&mut app).len(), 0);
    assert_eq!(app.toasts.queue.len(), 1, "a manual check says why not");
}

#[test]
fn an_instance_that_publishes_no_update_yet_is_checked_again_next_round() {
    let mut app = enabled();
    checking(&mut app);
    app.on(Event::Update(UpdateEvent::Checked(Err(Failure::Off(
        Disabled::NotPublished,
    )))));
    assert_ne!(app.update.phase, UpdatePhase::Disabled);
    assert_eq!(app.update.policy.off, None);
    let round = app.update.round;
    app.on(Event::Update(UpdateEvent::Due(round)));
    assert!(
        update_effects(&mut app)
            .iter()
            .any(|e| matches!(e, UpdateEffect::Check { .. }))
    );
}

#[test]
fn a_build_level_refusal_turns_the_updater_off() {
    let mut app = enabled();
    checking(&mut app);
    app.on(Event::Update(UpdateEvent::Checked(Err(Failure::Off(
        Disabled::Unsupported,
    )))));
    assert_eq!(app.update.phase, UpdatePhase::Disabled);
    assert_eq!(app.update.policy.off, Some(Disabled::Unsupported));
}
