//! The update prompt and the staged rollout as the window drives them: a held
//! release is not offered, a percent rollout admits by bucket, a floor forces
//! a required update that counts down and restarts, Later reminds again, On
//! quit installs as the app quits, a failed restart offers Retry, a version
//! is announced once, and closing with keep-running on keeps the app and says
//! so once.

use std::cell::Cell;
use std::path::PathBuf;
use std::time::Duration;

use systemprompt_ui_views::update::{UpdateFlowIntent, UpdateFlowStage, UpdatePillPhase};
use systemprompt_update::rollout::{ReleaseRollout, RolloutBucket};
use systemprompt_update::{UpdateInstant, UpdatePhase, UpdateStatus};
use uuid::Uuid;

use super::super::super::update::close::CloseChoice;
use super::super::super::update::{Checked, Failure, SavedUpdate, UpdateEffect, UpdateEvent};
use super::super::super::{Effect, Event, LiveApp};
use super::super::update_machine::{NEWER, app_with, checking, manifest, policy, update_effects};

const START: u64 = 1_000_000;

thread_local! {
    static NOW: Cell<u64> = const { Cell::new(START) };
}

fn clock() -> UpdateInstant {
    UpdateInstant(NOW.with(Cell::get))
}

fn at(secs: u64) {
    NOW.with(|now| now.set(secs));
}

fn app(saved: SavedUpdate) -> LiveApp {
    at(START);
    let mut app = app_with(saved, policy());
    app.update.clock = clock;
    app.take_effects();
    app
}

fn offered(rollout: Option<ReleaseRollout>) -> Event {
    Event::Update(UpdateEvent::Checked(Ok(Checked {
        status: UpdateStatus::Available {
            version: NEWER.to_owned(),
            notes_url: None,
        },
        manifest: systemprompt_update::ReleaseManifest {
            rollout,
            ..manifest(Some("- faster start"))
        },
        staged: None,
    })))
}

fn rollout(percent: Option<u8>, hold: bool) -> ReleaseRollout {
    ReleaseRollout {
        version: NEWER.to_owned(),
        orgs: None,
        percent,
        hold,
    }
}

fn downloads(app: &mut LiveApp) -> bool {
    update_effects(app)
        .iter()
        .any(|e| matches!(e, UpdateEffect::Download { .. }))
}

fn installs(app: &mut LiveApp) -> bool {
    update_effects(app)
        .iter()
        .any(|e| matches!(e, UpdateEffect::Install { .. }))
}

fn downloaded(app: &mut LiveApp) {
    app.on(Event::Update(UpdateEvent::Downloaded(Ok(PathBuf::from(
        "/cache/updates/update-0.87.1",
    )))));
}

fn ready(saved: SavedUpdate) -> LiveApp {
    let mut app = app(saved);
    checking(&mut app);
    app.on(offered(None));
    downloaded(&mut app);
    app
}

fn bucket(last: u32) -> RolloutBucket {
    let mut bytes = [0u8; 16];
    bytes[12..].copy_from_slice(&last.to_be_bytes());
    RolloutBucket::from_install_id(&Uuid::from_bytes(bytes))
}

fn remind(app: &mut LiveApp) -> Option<Duration> {
    update_effects(app).iter().find_map(|e| match e {
        UpdateEffect::Remind { after, .. } => Some(*after),
        _ => None,
    })
}

#[test]
fn a_held_release_is_not_offered() {
    let mut app = app(SavedUpdate::default());
    checking(&mut app);
    app.on(offered(Some(rollout(None, true))));
    assert!(!downloads(&mut app));
    assert!(matches!(app.update.phase, UpdatePhase::UpToDate { .. }));
    assert_eq!(
        app.update_pill_model().phase,
        UpdatePillPhase::Held {
            version: NEWER.to_owned()
        }
    );
}

#[test]
fn a_percent_rollout_admits_by_bucket() {
    let mut inside = app(SavedUpdate::default());
    inside.update.rollout.bucket = Some(bucket(0));
    checking(&mut inside);
    inside.on(offered(Some(rollout(Some(10), false))));
    assert!(downloads(&mut inside));
    let mut outside = app(SavedUpdate::default());
    outside.update.rollout.bucket = Some(bucket(u32::MAX));
    checking(&mut outside);
    outside.on(offered(Some(rollout(Some(10), false))));
    assert!(!downloads(&mut outside));
    assert!(outside.update.rollout.held.is_some());
}

#[test]
fn a_floor_forces_a_required_update_that_counts_down_and_restarts() {
    let mut app = app(SavedUpdate {
        auto_download: false,
        ..SavedUpdate::default()
    });
    app.update.rollout.floor = Some(NEWER.to_owned());
    checking(&mut app);
    app.on(offered(Some(rollout(None, true))));
    assert!(downloads(&mut app), "the floor downloads even when held");
    downloaded(&mut app);
    let flow = app.update_flow_model();
    assert!(flow.open && flow.is_required());
    assert_eq!(flow.required, Some(60));
    assert_eq!(remind(&mut app), Some(Duration::from_secs(1)));
    app.update_flow_intent(UpdateFlowIntent::Later);
    assert!(app.update_flow_model().is_required(), "no dismiss");
    at(START + 60);
    let round = app.update.prompt_round;
    app.on(Event::Update(UpdateEvent::Remind(round)));
    assert!(installs(&mut app));
}

#[test]
fn later_rearms_the_reminder_and_announces_again() {
    let mut app = ready(SavedUpdate::default());
    app.take_effects();
    app.update_flow_intent(UpdateFlowIntent::Later);
    assert!(!app.update.flow.open);
    assert_eq!(remind(&mut app), Some(Duration::from_hours(4)));
    at(START + 4 * 3_600);
    let round = app.update.prompt_round;
    app.on(Event::Update(UpdateEvent::Remind(round)));
    assert!(app.update.flow.open);
}

#[test]
fn on_quit_installs_as_the_app_quits() {
    let mut app = ready(SavedUpdate::default());
    app.take_effects();
    app.update_flow_intent(UpdateFlowIntent::OnQuit);
    assert_eq!(app.update_flow_model().stage, UpdateFlowStage::OnQuit);
    assert!(app.quit_waits(), "the quit waits for the install");
    assert!(installs(&mut app));
    app.on(Event::Update(UpdateEvent::Installed(Ok(()))));
    assert!(app.take_effects().iter().any(|e| matches!(e, Effect::Quit)));
    assert!(!app.quit_waits(), "the second quit goes");
}

#[test]
fn a_failed_restart_offers_retry() {
    let mut app = ready(SavedUpdate::default());
    app.take_effects();
    app.update_flow_intent(UpdateFlowIntent::RestartNow);
    assert!(installs(&mut app));
    app.on(Event::Update(UpdateEvent::Installed(Err(
        Failure::Message("locked".to_owned()),
    ))));
    assert_eq!(
        app.update_pill_model().phase,
        UpdatePillPhase::Failed {
            version: NEWER.to_owned()
        }
    );
    assert_eq!(
        app.update_flow_model().stage,
        UpdateFlowStage::Failed {
            reason: "locked".to_owned()
        }
    );
    app.update_flow_intent(UpdateFlowIntent::Retry);
    assert!(installs(&mut app));
}

#[test]
fn a_version_is_announced_once_and_kept() {
    let mut first = ready(SavedUpdate::default());
    assert!(first.update.flow.open);
    let kept = first.take_effects().into_iter().find_map(|e| match e {
        Effect::SavePrefs(prefs) => prefs.update.announced,
        _ => None,
    });
    assert_eq!(kept.as_deref(), Some(NEWER));
    let again = ready(SavedUpdate {
        announced: Some(NEWER.to_owned()),
        ..SavedUpdate::default()
    });
    assert!(!again.update.flow.open);
}

#[test]
fn closing_with_keep_running_keeps_the_app_and_says_so_once() {
    let mut app = app(SavedUpdate::default());
    assert_eq!(app.close_choice(), CloseChoice::Note);
    assert!(app.keep_running_model().first_close);
    app.update_flow_intent(UpdateFlowIntent::KeepRunning);
    assert!(
        update_effects(&mut app)
            .iter()
            .any(|e| matches!(e, UpdateEffect::Hide))
    );
    assert!(!app.keep_running_model().first_close);
    assert_eq!(app.close_choice(), CloseChoice::Close);
    app.update_flow_intent(UpdateFlowIntent::ToggleKeepRunning);
    assert_eq!(app.close_choice(), CloseChoice::Quit);
}

#[test]
fn the_palette_offers_only_what_the_phase_allows() {
    let idle = app(SavedUpdate::default());
    assert!(!idle.update_offers(&UpdateFlowIntent::RestartNow));
    assert!(!idle.update_offers(&UpdateFlowIntent::Retry));
    assert!(idle.update_offers(&UpdateFlowIntent::Support));
    let mut waiting = ready(SavedUpdate::default());
    assert!(waiting.update_offers(&UpdateFlowIntent::RestartNow));
    assert!(waiting.update_offers(&UpdateFlowIntent::Later));
    assert!(!waiting.update_offers(&UpdateFlowIntent::Retry));
    waiting.take_effects();
    waiting.update_flow_intent(UpdateFlowIntent::RestartNow);
    waiting.on(Event::Update(UpdateEvent::Installed(Err(
        Failure::Message("locked".to_owned()),
    ))));
    assert!(waiting.update_offers(&UpdateFlowIntent::Retry));
    assert!(!waiting.update_offers(&UpdateFlowIntent::Later));
}
