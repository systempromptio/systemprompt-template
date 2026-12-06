//! The sidebar foot's status from the window: the host hands the active
//! account's trouble and the updater's stage to the drawn foot, a press
//! does what the pill says, and the palette's Preview status steps the
//! simulator on canary and dev and answers why it has none on a release.

use chrono::Utc;
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_harness::client::instances::{LapseReason, LapseRecord};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::frame::status_pill::{PillAction, PillKind};
use systemprompt_ui_views::frame::{CHANNEL_TAG_KEY, FrameOffers};
use systemprompt_update::UpdatePhase;

use super::super::{LiveApp, accounts, foot_status, palette, view};
use super::accounts_instances::signed_in_two;
use super::signed_in;

const WINDOW: (f32, f32) = (1400.0, 900.0);

fn drawn(app: LiveApp) -> Vec<(Option<String>, Option<String>)> {
    let mut rt = Runtime::new(app, view::view, WINDOW, Env::new(false, 1.0));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .map(|e| (e.key, e.label))
        .collect()
}

fn keyed(all: &[(Option<String>, Option<String>)], key: &str) -> bool {
    all.iter().any(|(k, _)| k.as_deref() == Some(key))
}

fn labelled(all: &[(Option<String>, Option<String>)], label: &str) -> bool {
    all.iter().any(|(_, l)| l.as_deref() == Some(label))
}

fn lapsed() -> LiveApp {
    let mut app = signed_in_two();
    app.edit_ledger(|l| {
        l.lapse(
            &AccountId::new("acme"),
            LapseRecord {
                reason: LapseReason::SessionEnded,
                at: Utc::now(),
                kept: true,
                was_active: true,
            },
        );
    });
    app
}

fn toasts(app: &LiveApp) -> Vec<String> {
    let shown = app.toasts.queue.shown();
    shown.iter().map(|q| q.spec.title.clone()).collect()
}

#[test]
fn a_lapsed_account_draws_the_pill_in_the_foot_and_a_press_opens_accounts() {
    let mut app = lapsed();
    let pill = foot_status::pill(&app);
    assert_eq!(pill.as_ref().map(|p| p.kind), Some(PillKind::Account));
    let label = pill.map(|p| p.label).unwrap_or_default();
    let all = drawn(lapsed());
    assert!(keyed(&all, "foot-status"), "the foot draws its status line");
    assert!(labelled(&all, &label), "the pill says {label}");
    foot_status::press(&mut app);
    assert!(accounts::is_open(&app));
}

#[test]
fn a_staged_update_is_the_pill_and_installs_on_press() {
    let mut app = signed_in();
    app.update.phase = UpdatePhase::Ready {
        version: "9.9.9".to_owned(),
    };
    let pill = foot_status::pill(&app);
    assert_eq!(pill.as_ref().map(|p| p.kind), Some(PillKind::Install));
    assert_eq!(pill.and_then(|p| p.action), Some(PillAction::Install));
    assert!(keyed(&drawn(app), "status-pill"));
}

#[test]
fn a_quiet_release_window_draws_no_status_line() {
    let app = signed_in();
    assert_eq!(foot_status::pill(&app), None);
    let all = drawn(app);
    assert!(!keyed(&all, "foot-status"));
    assert!(!keyed(&all, CHANNEL_TAG_KEY));
}

#[test]
fn preview_status_is_listed_and_answers_why_on_a_release_build() {
    let mut app = signed_in();
    let listed = palette::entries(&app, FrameOffers::ALL, &[]);
    assert!(listed.iter().any(|e| e.id == foot_status::PREVIEW_ID));
    palette::run(&mut app, foot_status::PREVIEW_ID);
    assert_eq!(app.status_preview, None);
    assert_eq!(toasts(&app).len(), 1, "the release build says why");
}

#[test]
fn preview_status_steps_every_state_on_canary_then_gives_the_real_one_back() {
    let mut app = signed_in();
    app.update.policy.channel = "canary";
    assert!(keyed(&drawn(signed_canary()), CHANNEL_TAG_KEY));
    let mut kinds = Vec::new();
    for step in 0..5 {
        palette::run(&mut app, foot_status::PREVIEW_ID);
        assert_eq!(app.status_preview, Some(step));
        kinds.push(foot_status::pill(&app).map(|p| p.kind));
    }
    assert_eq!(
        kinds,
        [
            Some(PillKind::Account),
            Some(PillKind::Install),
            Some(PillKind::Downloading),
            Some(PillKind::Connected),
            None,
        ]
    );
    palette::run(&mut app, foot_status::PREVIEW_ID);
    assert_eq!(app.status_preview, None);
    assert!(!toasts(&app).is_empty(), "each step raises a toast");
}

#[test]
fn a_simulated_pill_press_only_says_so() {
    let mut app = signed_in();
    app.update.policy.channel = "dev";
    palette::run(&mut app, foot_status::PREVIEW_ID);
    let before = toasts(&app).len();
    foot_status::press(&mut app);
    assert!(!accounts::is_open(&app));
    assert!(toasts(&app).len() >= before);
}

fn signed_canary() -> LiveApp {
    let mut app = signed_in();
    app.update.policy.channel = "canary";
    app
}

#[test]
fn escape_ends_a_running_status_preview_and_says_so() {
    use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods};
    let mut app = signed_in();
    app.update.policy.channel = "canary";
    let escape = KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    };
    assert!(
        !foot_status::escape(&mut app, &escape),
        "no preview, no take"
    );
    palette::run(&mut app, foot_status::PREVIEW_ID);
    let before = toasts(&app).len();
    assert!(foot_status::escape(&mut app, &escape));
    assert_eq!(app.status_preview, None);
    assert!(toasts(&app).len() > before, "ending it raises a toast");
}
