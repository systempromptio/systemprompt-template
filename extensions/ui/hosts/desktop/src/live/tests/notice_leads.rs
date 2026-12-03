//! Where a notice leads and what a refused destination says: each subject
//! kind opens its page (a session in the centre, a document or fact in the
//! working pane, anything else the row's detail), the unread figure the
//! header and the sidebar share, a press on a destination the instance does
//! not offer raising its reason and opening nothing, and the inbox's key
//! table holding only what this host draws.

use systemprompt_harness::members::notifications::{Notification, NotificationsHandle};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{DestinationView, WorkSubject};
use systemprompt_ui_views::notifications::{
    NOT_STATED, NotificationIntent, NotificationOpening, Subject, closed, notification_bindings,
};
use systemprompt_ui_views::transcript::{Make, RowRef};

use super::super::destinations::brain::BrainEffect;
use super::super::destinations::notice_intents::open_notice;
use super::super::destinations::notice_rows::{Lead, lead};
use super::super::destinations::notifications::{self, NoticeEvent};
use super::super::destinations::{self, drive, unread_count};
use super::super::effect::Listed;
use super::super::members::messages::MessagesEffect;
use super::super::members::{MESSAGES_ID, MemberEffect, entries};
use super::super::{Effect, Event, LiveApp, intents};
use super::inbox::{fed, inbox_of};
use super::sessions::row;
use super::work_pane::DOCUMENT;
use super::{session, signed_in};

const FACT: &str = "m_5b2e8c1d-3f4a-4b6c-9d7e-0a1b2c3d4e5f";

fn notice(subjects: &serde_json::Value, document: Option<&str>) -> Notification {
    let at = "2026-11-30T09:00:00Z";
    serde_json::from_value(serde_json::json!({
        "id": "00000000-0000-4000-8000-000000000001",
        "recipient": "8b1d6f0e-2c4a-4f7e-9a51-3d2e6c7b9f10",
        "kind": "document.comment.mentioned",
        "stream": null,
        "actor": "2f6e8d4a-91b3-4c5e-8f07-6a1d3b9e2c45",
        "actor_is_agent": false,
        "via_agent": null,
        "subjects": subjects,
        "attention": "silent",
        "attention_reason": "sender",
        "action": {
            "prompt": "p",
            "open_url": null,
            "document_id": document,
            "kind": "document.comment.mentioned",
            "actor": "2f6e8d4a-91b3-4c5e-8f07-6a1d3b9e2c45"
        },
        "title": "Priya mentioned you",
        "body": "p",
        "coalesce_count": 1,
        "first_event_at": at,
        "last_event_at": at,
        "created_at": at,
        "read_at": null,
        "escalated_from": null,
        "escalation_note": null,
        "held_until": null,
        "delivery_state": "delivered",
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn about(kind: &str, id: &str) -> Notification {
    notice(&serde_json::json!([{ "kind": kind, "id": id }]), None)
}

fn admitting(ids: &[&str]) -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10)],
        children: Vec::new(),
    })));
    app.on(Event::Enabled(Some(
        ids.iter().map(|id| (*id).to_owned()).collect(),
    )));
    app.take_effects();
    app
}

fn everything() -> LiveApp {
    admitting(&[notifications::ID, drive::ID, "brain", "governance"])
}

fn row_ref() -> RowRef {
    RowRef("00000000-0000-4000-8000-000000000001".to_owned())
}

#[test]
fn a_notice_about_a_listed_session_opens_it_in_the_centre() {
    let mut app = everything();
    let n = about("session", session(1).as_ref());
    assert_eq!(lead(&app, &n), Lead::Session(session(1)));
    open_notice(&mut app, &row_ref(), &n);
    assert_eq!(app.current(), Some(&session(1)));
}

#[test]
fn a_notice_about_a_document_opens_it_in_the_pane() {
    for n in [
        about("document", DOCUMENT),
        notice(&serde_json::json!([]), Some(DOCUMENT)),
    ] {
        let mut app = everything();
        assert_eq!(lead(&app, &n), Lead::Document(DOCUMENT.to_owned()));
        open_notice(&mut app, &row_ref(), &n);
        assert!(matches!(
            app.work.pane.current(),
            Some(WorkSubject::Document { id, .. }) if id == DOCUMENT
        ));
    }
}

#[test]
fn a_notice_about_a_fact_opens_it_in_the_pane_and_reads_it() {
    let mut app = everything();
    let n = about("brain_fact", FACT);
    assert_eq!(lead(&app, &n), Lead::Fact(FACT.to_owned()));
    open_notice(&mut app, &row_ref(), &n);
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::Fact { id, .. }) if id == FACT
    ));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Brain(BrainEffect::Fact(id)) if id.as_str() == FACT))
    );
}

#[test]
fn a_subject_with_no_page_here_opens_the_row_s_detail() {
    let unlisted = session(9);
    let cases = [
        about("issue_report", "r-1"),
        about("approval", "call-7"),
        about("session", unlisted.as_ref()),
        notice(&serde_json::json!([]), None),
    ];
    for n in cases {
        let mut app = everything();
        assert_eq!(lead(&app, &n), Lead::Detail);
        open_notice(&mut app, &row_ref(), &n);
        assert!(matches!(
            app.work.pane.current(),
            Some(WorkSubject::Notice { id, .. }) if *id == row_ref().0
        ));
    }
}

#[test]
fn a_document_notice_opens_its_detail_while_the_drive_is_not_admitted() {
    let mut app = admitting(&[notifications::ID]);
    let n = about("document", DOCUMENT);
    assert_eq!(lead(&app, &n), Lead::Detail);
    open_notice(&mut app, &row_ref(), &n);
    assert!(!drive::is_open(&app));
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::Notice { .. })
    ));
}

#[test]
fn opening_a_notice_the_feed_no_longer_holds_opens_its_detail_saying_so() {
    let mut app = everything();
    notifications::intent(&mut app, NotificationIntent::Open(row_ref()));
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::Notice { .. })
    ));
    assert_eq!(app.notices.opening(), Some(NotificationOpening::Unknown));
}

#[test]
fn the_unread_figure_is_the_sidebar_s_and_none_until_admitted() {
    let mut app = signed_in();
    assert_eq!(unread_count(&app), 0);
    app.on(Event::Enabled(Some(vec!["governance".to_owned()])));
    assert_eq!(unread_count(&app), 0);
    app.on(Event::Enabled(Some(vec![notifications::ID.to_owned()])));
    let withheld = NotificationsHandle::new().snapshot();
    app.on(Event::Notifications(NoticeEvent::Inbox(withheld)));
    let shown = notifications::entry(&app).and_then(|d| d.count);
    assert_eq!(
        unread_count(&app),
        usize::try_from(shown.unwrap_or(0)).unwrap_or(usize::MAX)
    );
}

fn toast(app: &LiveApp) -> (String, Option<String>) {
    let shown = app.toasts.queue.shown();
    assert_eq!(shown.len(), 1, "one toast says why");
    (
        shown[0].spec.title.clone(),
        shown[0].spec.description.clone(),
    )
}

#[test]
fn a_press_on_a_refused_destination_says_why_and_opens_nothing() {
    let mut app = admitting(&["governance"]);
    intents::frame(&mut app, FrameIntent::OpenDestination(drive::ID.to_owned()));
    assert!(app.work.pane.is_empty());
    let (title, why) = toast(&app);
    assert_eq!(title, closed(DestinationView::Drive.name()));
    assert_eq!(why, destinations::refusal(&app, DestinationView::Drive));
    assert!(why.is_some_and(|w| !w.is_empty()));
}

#[test]
fn a_press_before_the_instance_has_said_names_that() {
    let mut app = signed_in();
    intents::frame(
        &mut app,
        FrameIntent::OpenDestination(notifications::ID.to_owned()),
    );
    assert!(!notifications::is_open(&app));
    assert_eq!(toast(&app).1.as_deref(), Some(NOT_STATED));
}

#[test]
fn an_admitted_destination_opens_without_a_toast() {
    let mut app = everything();
    intents::frame(&mut app, FrameIntent::OpenDestination(drive::ID.to_owned()));
    assert!(drive::is_open(&app));
    assert!(app.toasts.queue.is_empty());
    assert_eq!(
        destinations::refusal(&app, DestinationView::Governance),
        None
    );
}

#[test]
fn the_inbox_key_table_offers_only_what_this_host_draws() {
    let phone_only = [
        NotificationIntent::AskForAccess,
        NotificationIntent::AllowPush,
        NotificationIntent::OpenPushSettings,
        NotificationIntent::RegisterPush,
        NotificationIntent::RevokePush,
    ];
    for binding in notification_bindings() {
        if let Make::Plain(intent) = &binding.make {
            assert!(!phone_only.contains(intent), "{intent:?} is listed");
        }
    }
}

#[test]
fn the_unread_figure_follows_read_and_unread() {
    let mut app = everything();
    let feed = vec![fed(1, false), fed(2, false), fed(3, true)];
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(feed))));
    assert_eq!(unread_count(&app), 2);
    notifications::intent(&mut app, NotificationIntent::MarkRead(row_ref()));
    assert_eq!(unread_count(&app), 1, "a mark in flight is drawn read");
    let after = vec![fed(1, true), fed(2, false), fed(3, true)];
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(after))));
    assert_eq!(unread_count(&app), 1);
    let none = vec![fed(1, true), fed(2, true)];
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(none))));
    assert_eq!(unread_count(&app), 0);
    assert_eq!(notifications::entry(&app).and_then(|d| d.count), None);
}

#[test]
fn a_notice_about_a_conversation_opens_its_thread_in_messages() {
    let mut app = everything();
    let n = about("msg_conversation", "k1");
    assert_eq!(lead(&app, &n), Lead::Conversation("k1".to_owned()));
    open_notice(&mut app, &row_ref(), &n);
    assert!(super::super::work::shows(&app, DestinationView::Messages));
    assert_eq!(
        app.members.messages.open.as_ref().map(|t| t.id.as_str()),
        Some("k1")
    );
    assert!(app.take_effects().iter().any(|e| matches!(
        e,
        Effect::Members(MemberEffect::Messages(MessagesEffect::Thread(id))) if id.as_str() == "k1"
    )));
}

#[test]
fn a_posted_message_is_one_row_pointing_at_the_thread_and_counted_apart_from_messages() {
    let mut app = everything();
    let posted = about("msg_conversation", "k1");
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(vec![
        posted,
    ]))));
    let today = chrono::Local::now().date_naive();
    let sessions = &app.sessions;
    let with = app
        .notices
        .model((sessions, true), chrono::Utc::now(), today);
    assert!(matches!(&with.notices[0].subject, Subject::Conversation(id) if id.0 == "k1"));
    let without = app
        .notices
        .model((sessions, false), chrono::Utc::now(), today);
    assert_eq!(without.notices[0].subject, Subject::Feed);
    assert_eq!(notifications::entry(&app).and_then(|d| d.count), Some(1));
    let messages = entries(&app).into_iter().find(|d| d.id == MESSAGES_ID);
    assert_eq!(
        messages.and_then(|d| d.count),
        None,
        "its own source says none"
    );
}
