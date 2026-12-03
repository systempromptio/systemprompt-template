//! The Messages destination: the list brings the unread count to the
//! sidebar, an opened thread is marked read up to its newest message, and a
//! send carries the open Drive document and clears the composer.

use chrono::Utc;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::business::MessagesIntent;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::OpenDocument;
use super::super::members::error::{MembersError, from_answer};
use super::super::members::ids::{ChatMessageId, ConversationId, MemberUserId};
use super::super::members::messages::{self, MessagesEffect, MessagesEvent};
use super::super::members::messages_run::refused;
use super::super::members::palette::{palette_entries, run_palette};
use super::super::members::wire_messages::{AuthorKind, ConversationView, MessageView, Mode};
use super::super::members::{MESSAGES_ID, MemberEffect, MemberEvent, entries};
use super::super::{Effect, Event, LiveApp, work};
use super::signed_in;

fn message_effects(app: &mut LiveApp) -> Vec<MessagesEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Members(MemberEffect::Messages(m)) => Some(m),
            _ => None,
        })
        .collect()
}

fn heard(app: &mut LiveApp, event: MessagesEvent) {
    app.on(Event::Members(MemberEvent::Messages(event)));
}

fn conversation(unread: i64) -> ConversationView {
    ConversationView {
        id: ConversationId::new("k1"),
        kind: "channel".to_owned(),
        name: Some("sales".to_owned()),
        members: vec![MemberUserId::new("u1")],
        last_seq: 3,
        unread,
        mode: Mode::H2h,
    }
}

fn message(seq: i64) -> MessageView {
    MessageView {
        id: ChatMessageId::new(format!("m{seq}")),
        seq,
        author_id: MemberUserId::new("u1"),
        author_kind: AuthorKind::Person,
        agent_label: None,
        body: "hello".to_owned(),
        attachments: Vec::new(),
        created_at: Utc::now(),
        edited_at: None,
        deleted_at: None,
    }
}

#[test]
fn the_list_brings_its_unread_count_to_the_sidebar() {
    let mut app = signed_in();
    app.take_effects();
    work::open_destination(&mut app, DestinationView::Messages);
    assert!(matches!(
        message_effects(&mut app).as_slice(),
        [MessagesEffect::List]
    ));
    heard(
        &mut app,
        MessagesEvent::Listed(Ok((vec![conversation(2)], 2))),
    );
    let row = entries(&app).into_iter().find(|d| d.id == MESSAGES_ID);
    assert!(row.is_some_and(|d| d.count == Some(2) && d.selected));
}

#[test]
fn an_opened_thread_is_marked_read_to_its_newest_message() {
    let mut app = signed_in();
    heard(
        &mut app,
        MessagesEvent::Listed(Ok((vec![conversation(2)], 2))),
    );
    messages::intent(&mut app, MessagesIntent::Open(RowRef("k1".to_owned())));
    assert!(matches!(
        message_effects(&mut app).as_slice(),
        [MessagesEffect::Thread(_)]
    ));
    heard(
        &mut app,
        MessagesEvent::Thread {
            id: ConversationId::new("k1"),
            result: Ok(vec![message(3), message(1)]),
        },
    );
    assert!(matches!(
        message_effects(&mut app).as_slice(),
        [MessagesEffect::MarkRead { seq: 3, .. }]
    ));
    assert_eq!(app.members.messages.unread, 0);
    let thread = app.members.messages.model(app.locale, false, &[]).thread;
    assert!(thread.is_some_and(|t| t.load == PageLoad::Ready
        && t.messages.len() == 2
        && t.title == "#sales"));
}

#[test]
fn a_send_carries_the_open_document_and_clears_the_composer() {
    let mut app = signed_in();
    heard(
        &mut app,
        MessagesEvent::Listed(Ok((vec![conversation(0)], 0))),
    );
    messages::intent(&mut app, MessagesIntent::Open(RowRef("k1".to_owned())));
    heard(
        &mut app,
        MessagesEvent::Thread {
            id: ConversationId::new("k1"),
            result: Ok(Vec::new()),
        },
    );
    let document = DocumentId::try_new("0b6f8a52-8f6e-4a3c-9a43-2f9a9d3c1e11".to_owned());
    assert!(document.is_ok());
    if let Ok(id) = document {
        app.drive.open = Some(OpenDocument {
            id,
            name: "Plan".to_owned(),
            read: None,
        });
    }
    messages::intent(&mut app, MessagesIntent::AttachOpenDocument);
    messages::intent(&mut app, MessagesIntent::AttachOpenDocument);
    assert_eq!(app.members.messages.attachments.len(), 1, "attached once");
    app.members.messages.draft.replace_text("see the plan");
    let _ = message_effects(&mut app);
    messages::intent(&mut app, MessagesIntent::Send);
    let effects = message_effects(&mut app);
    assert!(
        matches!(effects.as_slice(), [MessagesEffect::Send { attachments, body, .. }] if attachments.len() == 1 && body == "see the plan")
    );
    heard(
        &mut app,
        MessagesEvent::Sent {
            id: ConversationId::new("k1"),
            result: Ok(message(1)),
        },
    );
    assert!(app.members.messages.draft.text.is_empty());
    assert!(app.members.messages.attachments.is_empty());
}

#[test]
fn refresh_retry_and_close_read_again() {
    let mut app = signed_in();
    messages::intent(&mut app, MessagesIntent::Refresh);
    messages::intent(&mut app, MessagesIntent::Retry);
    assert!(matches!(
        message_effects(&mut app).as_slice(),
        [MessagesEffect::List, MessagesEffect::List]
    ));
    heard(
        &mut app,
        MessagesEvent::Listed(Ok((vec![conversation(0)], 0))),
    );
    messages::intent(&mut app, MessagesIntent::Open(RowRef("k1".to_owned())));
    messages::intent(&mut app, MessagesIntent::Retry);
    assert!(matches!(
        message_effects(&mut app).as_slice(),
        [MessagesEffect::Thread(_), MessagesEffect::Thread(_)]
    ));
    messages::intent(&mut app, MessagesIntent::CloseThread);
    assert!(app.members.messages.open.is_none());
    assert!(matches!(
        message_effects(&mut app).as_slice(),
        [MessagesEffect::List]
    ));
}

#[test]
fn a_removed_attachment_stays_off_the_next_send() {
    let mut app = signed_in();
    let document = DocumentId::try_new("0b6f8a52-8f6e-4a3c-9a43-2f9a9d3c1e11".to_owned());
    assert!(document.is_ok());
    if let Ok(id) = document {
        app.members.messages.attachments = vec![(id.clone(), "Plan".to_owned())];
        messages::intent(
            &mut app,
            MessagesIntent::RemoveAttachment(RowRef(id.to_string())),
        );
    }
    assert!(app.members.messages.attachments.is_empty());
}

#[test]
fn a_failed_read_keeps_what_was_shown_and_a_failed_send_says_why() {
    let mut app = signed_in();
    heard(
        &mut app,
        MessagesEvent::Listed(Err(MembersError::NotServed)),
    );
    assert!(matches!(app.members.messages.load, PageLoad::Failed { .. }));
    heard(
        &mut app,
        MessagesEvent::Listed(Ok((vec![conversation(0)], 0))),
    );
    heard(
        &mut app,
        MessagesEvent::Listed(Err(MembersError::Forbidden)),
    );
    assert_eq!(app.members.messages.load, PageLoad::Ready);
    messages::intent(&mut app, MessagesIntent::Open(RowRef("k1".to_owned())));
    heard(
        &mut app,
        MessagesEvent::Thread {
            id: ConversationId::new("k1"),
            result: Ok(Vec::new()),
        },
    );
    app.members.messages.draft.replace_text("hi");
    messages::intent(&mut app, MessagesIntent::Send);
    heard(
        &mut app,
        MessagesEvent::Sent {
            id: ConversationId::new("k1"),
            result: Err(MembersError::Forbidden),
        },
    );
    let thread = app.members.messages.open.as_ref();
    assert!(thread.is_some_and(|t| !t.sending && t.failed.is_some()));
    assert_eq!(app.members.messages.draft.text, "hi", "the draft is kept");
    heard(
        &mut app,
        MessagesEvent::Marked(Err(MembersError::NoInstance)),
    );
}

#[test]
fn with_no_instance_every_effect_answers_so_and_a_missing_route_is_not_served() {
    let none = MembersError::NoInstance;
    assert!(matches!(
        refused(MessagesEffect::List, none.clone()),
        MessagesEvent::Listed(Err(MembersError::NoInstance))
    ));
    assert!(matches!(
        refused(MessagesEffect::Thread(ConversationId::new("k1")), none),
        MessagesEvent::Thread { result: Err(_), .. }
    ));
    assert_eq!(from_answer(404, b""), MembersError::NotServed);
    assert_eq!(from_answer(403, b"{}"), MembersError::Forbidden);
    assert_eq!(
        from_answer(400, br#"{"error":"too long"}"#),
        MembersError::Refused("too long".to_owned())
    );
}

#[test]
fn the_palette_offers_messages_entries_only_while_the_page_is_open() {
    let mut app = signed_in();
    assert!(palette_entries(&app).is_empty());
    work::open_destination(&mut app, DestinationView::Messages);
    let _ = message_effects(&mut app);
    heard(
        &mut app,
        MessagesEvent::Listed(Ok((vec![conversation(0)], 0))),
    );
    let entries = palette_entries(&app);
    assert!(entries.len() >= 5, "the plain entries and Open are offered");
    assert!(run_palette(&mut app, &entries[0].id));
    assert!(matches!(
        message_effects(&mut app).as_slice(),
        [MessagesEffect::List]
    ));
    assert!(!run_palette(&mut app, "Session:x"));
}
