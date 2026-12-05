//! The toasts: a failure the window would only have logged becomes a toast
//! whose Open goes to its subject, a failure on what is on screen stays
//! where it is drawn, a toast leaves at its timeout, an inbox with
//! nothing new raises none, and a Drive sync conflict raises one toast when
//! it first appears.

use systemprompt_device_members::notifications::NotificationsHandle;
use systemprompt_drive::DriveStatus;
use systemprompt_drive::sync::ConflictNotice;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::composer::SendPhase;
use systemprompt_ui_views::docks::{DockNotice, NoticeKind};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::settings::SettingsSection;

use super::super::destinations::drive::{self, DriveEvent};
use super::super::destinations::notifications::NoticeEvent;
use super::super::effect::Listed;
use super::super::toasts::{
    self, DELETE_FAILED, DRIVE_CONFLICT, SEND_FAILED, SIGN_OUT_FAILED, ToastSubject,
};
use super::super::{Effect, Event, LiveApp, intents};
use super::sessions::row;
use super::{failed, session, signed_in};

fn two_open() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20)],
        children: Vec::new(),
    })));
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    intents::frame(&mut app, FrameIntent::SelectSession(session(2)));
    app.take_effects();
    app
}

fn first_toast(app: &LiveApp) -> (u64, String) {
    let shown = app.toasts.queue.shown();
    assert_eq!(shown.len(), 1);
    (shown[0].id, shown[0].spec.title.clone())
}

#[test]
fn a_send_that_failed_off_screen_is_a_toast_that_opens_its_session() {
    let mut app = two_open();
    app.on(Event::Sent {
        id: session(1),
        result: Err(failed("the engine stopped")),
    });
    let (id, title) = first_toast(&app);
    assert_eq!(title, SEND_FAILED.text(Locale::En));
    assert_eq!(
        app.toasts.subject(id),
        Some(&ToastSubject::Session(session(1)))
    );
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::WakeToasts(_)))
    );
    toasts::open(&mut app, id);
    assert_eq!(app.current(), Some(&session(1)));
    assert_eq!(app.toasts.queue.len(), 0);
}

#[test]
fn a_send_that_failed_on_the_open_session_stays_in_the_composers_place() {
    let mut app = two_open();
    app.on(Event::Sent {
        id: session(2),
        result: Err(failed("the engine stopped")),
    });
    // Why: the failure takes the composer's place as its notice (F-D29).
    assert!(matches!(
        app.dock.notice(NoticeKind::SendFailed),
        Some(DockNotice::SendFailed(f)) if f.cause.contains("stopped")
    ));
    assert_eq!(app.composer.phase, SendPhase::Idle);
    assert_eq!(app.toasts.queue.len(), 0);
}

#[test]
fn a_delete_that_failed_off_screen_is_a_toast() {
    let mut app = two_open();
    app.on(Event::Deleted {
        id: session(1),
        result: Err(failed("locked")),
    });
    let (id, title) = first_toast(&app);
    assert_eq!(title, DELETE_FAILED.text(Locale::En));
    assert_eq!(
        app.toasts.subject(id),
        Some(&ToastSubject::Session(session(1)))
    );
}

#[test]
fn a_refused_sign_out_away_from_settings_opens_the_account_section() {
    let mut app = signed_in();
    app.on(Event::SignedOut(Err(failed(
        "the credential store is locked",
    ))));
    let (id, title) = first_toast(&app);
    assert_eq!(title, SIGN_OUT_FAILED.text(Locale::En));
    toasts::open(&mut app, id);
    assert!(app.settings_open());
    assert_eq!(app.settings.section, Some(SettingsSection::Account));
}

#[test]
fn a_toast_leaves_at_its_timeout() {
    let mut app = signed_in();
    app.on(Event::SignedOut(Err(failed("locked"))));
    let deadline = app
        .toasts
        .queue
        .next_deadline()
        .unwrap_or_else(|| panic!("armed"));
    app.toasts_due_at(deadline - 0.5);
    assert_eq!(app.toasts.queue.len(), 1);
    app.toasts_due_at(deadline);
    assert_eq!(app.toasts.queue.len(), 0);
}

#[test]
fn an_inbox_with_nothing_new_raises_no_toast() {
    let mut app = signed_in();
    let held = NotificationsHandle::new().snapshot();
    app.on(Event::Notifications(NoticeEvent::Inbox(held.clone())));
    app.on(Event::Notifications(NoticeEvent::Inbox(held)));
    assert_eq!(app.toasts.queue.len(), 0);
}

fn conflict(path: &str) -> ConflictNotice {
    serde_json::from_value(serde_json::json!({
        "path": path,
        "sibling": format!("{path} (conflict)"),
        "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
        "detected_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn synced(conflicts: Vec<ConflictNotice>) -> Event {
    Event::Drive(DriveEvent::Sync(DriveStatus {
        conflicts,
        ..DriveStatus::default()
    }))
}

#[test]
fn a_drive_conflict_raises_one_toast_that_opens_the_sync_issues() {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![drive::ID.to_owned()])));
    app.on(synced(vec![conflict("Plan.md")]));
    let (id, title) = first_toast(&app);
    assert_eq!(title, DRIVE_CONFLICT.text(Locale::En));
    assert_eq!(app.toasts.subject(id), Some(&ToastSubject::DriveIssues));
    app.on(synced(vec![conflict("Plan.md")]));
    assert_eq!(app.toasts.queue.len(), 1);
    toasts::open(&mut app, id);
    assert!(drive::is_open(&app));
    assert!(app.drive.issues_open);
    assert_eq!(app.toasts.queue.len(), 0);
}

#[test]
fn a_drive_conflict_raises_no_toast_while_the_drive_is_open() {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![drive::ID.to_owned()])));
    intents::frame(&mut app, FrameIntent::OpenDestination(drive::ID.to_owned()));
    assert!(drive::is_open(&app));
    app.on(synced(vec![conflict("Plan.md")]));
    assert_eq!(app.toasts.queue.len(), 0);
}
