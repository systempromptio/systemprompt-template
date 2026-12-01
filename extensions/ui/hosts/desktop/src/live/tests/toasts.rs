//! The toasts: a failure the window would only have logged becomes a toast
//! whose Open goes to its subject, a failure on what is on screen stays
//! where it is drawn, a toast leaves at its timeout, and an inbox with
//! nothing new raises none.

use systemprompt_harness::members::notifications::NotificationsHandle;
use systemprompt_ui_views::composer::SendPhase;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::settings::SettingsSection;

use super::super::destinations::notifications::NoticeEvent;
use super::super::effect::Listed;
use super::super::toasts::{self, DELETE_FAILED, SEND_FAILED, SIGN_OUT_FAILED, ToastSubject};
use super::super::{Effect, Event, LiveApp, intents};
use super::sessions::row;
use super::{session, signed_in};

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
        result: Err("the engine stopped".to_owned()),
    });
    let (id, title) = first_toast(&app);
    assert_eq!(title, SEND_FAILED);
    assert_eq!(app.toasts.subject(id), Some(&ToastSubject::Session(session(1))));
    assert!(app.take_effects().iter().any(|e| matches!(e, Effect::WakeToasts(_))));
    toasts::open(&mut app, id);
    assert_eq!(app.current(), Some(&session(1)));
    assert!(app.toasts.queue.is_empty());
}

#[test]
fn a_send_that_failed_on_the_open_session_stays_in_the_composer() {
    let mut app = two_open();
    app.on(Event::Sent {
        id: session(2),
        result: Err("the engine stopped".to_owned()),
    });
    assert!(matches!(&app.composer.phase, SendPhase::Failed { cause } if cause.contains("stopped")));
    assert!(app.toasts.queue.is_empty());
}

#[test]
fn a_delete_that_failed_off_screen_is_a_toast() {
    let mut app = two_open();
    app.on(Event::Deleted {
        id: session(1),
        result: Err("locked".to_owned()),
    });
    let (id, title) = first_toast(&app);
    assert_eq!(title, DELETE_FAILED);
    assert_eq!(app.toasts.subject(id), Some(&ToastSubject::Session(session(1))));
}

#[test]
fn a_refused_sign_out_away_from_settings_opens_the_account_section() {
    let mut app = signed_in();
    app.on(Event::SignedOut(Err("the credential store is locked".to_owned())));
    let (id, title) = first_toast(&app);
    assert_eq!(title, SIGN_OUT_FAILED);
    toasts::open(&mut app, id);
    assert!(app.settings_open());
    assert_eq!(app.settings.section, Some(SettingsSection::Account));
}

#[test]
fn a_toast_leaves_at_its_timeout() {
    let mut app = signed_in();
    app.on(Event::SignedOut(Err("locked".to_owned())));
    let deadline = app.toasts.queue.next_deadline().unwrap_or_else(|| panic!("armed"));
    app.toasts_due_at(deadline - 0.5);
    assert_eq!(app.toasts.queue.len(), 1);
    app.toasts_due_at(deadline);
    assert!(app.toasts.queue.is_empty());
}

#[test]
fn an_inbox_with_nothing_new_raises_no_toast() {
    let mut app = signed_in();
    let held = NotificationsHandle::new().snapshot();
    app.on(Event::Notifications(NoticeEvent::Inbox(held.clone())));
    app.on(Event::Notifications(NoticeEvent::Inbox(held)));
    assert!(app.toasts.queue.is_empty());
}
