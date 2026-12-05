//! The Messages destination: the list brings the unread count to the
//! sidebar, an opened thread is marked read up to its newest message, and a
//! send carries the open Drive document and clears the composer.

use chrono::Utc;
use systemprompt_identifiers::DocumentId;
use systemprompt_messaging_wire::{
    Access, AuthorKind, ChatMessageId, ConversationClass, ConversationId, ConversationKind,
    ConversationView, Member, MemberId, MemberKind, MessageView, Visibility,
};
use systemprompt_ui_views::business::MessagesIntent;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::OpenDocument;
use super::super::members::messages::{self, MessagesEffect, MessagesEvent};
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
        kind: ConversationKind::Channel,
        class: ConversationClass::Group,
        visibility: Visibility::Private,
        name: Some("sales".to_owned()),
        members: vec![Member {
            id: MemberId::new("u1"),
            kind: MemberKind::User,
            last_read_seq: None,
        }],
        last_seq: 3,
        last_read_seq: 0,
        unread,
        turn_budget: None,
        created_at: Utc::now(),
        access: Access::Member,
        can_refill: false,
    }
}

fn message(seq: i64) -> MessageView {
    MessageView {
        id: ChatMessageId::new(format!("m{seq}")),
        conversation_id: ConversationId::new("k1"),
        seq,
        author_id: MemberId::new("u1"),
        author_kind: AuthorKind::User,
        body: "hello".to_owned(),
        attachments: Vec::new(),
        card: None,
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
        [MessagesEffect::List, MessagesEffect::Directory]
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
    let thread = app.members.messages.model(app.locale, false).thread;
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
    assert_eq!(app.members.messages.draft.text.len(), 0);
    assert_eq!(app.members.messages.attachments.len(), 0);
}
