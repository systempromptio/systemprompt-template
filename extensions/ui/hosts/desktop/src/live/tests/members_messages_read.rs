//! A direct conversation marks the person's newest line the other member
//! has read, and only that one; a group marks nothing.

use chrono::Utc;
use systemprompt_identifiers::UserId;
use systemprompt_messaging_wire::{
    Access, AuthorKind, ChatMessageId, ConversationClass, ConversationId, ConversationKind,
    ConversationView, Directory, Member, MemberId, MemberKind, MessageView, Person, Visibility,
};
use systemprompt_ui_views::business::MessagesIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::members::MemberEvent;
use super::super::members::messages::{self, MessagesEvent};
use super::super::{Event, LiveApp};
use super::signed_in;

fn heard(app: &mut LiveApp, event: MessagesEvent) {
    app.on(Event::Members(MemberEvent::Messages(event)));
}

fn person(id: &str) -> Person {
    Person {
        id: UserId::new(id),
        username: id.to_owned(),
        display_name: Some(id.to_owned()),
    }
}

fn member(id: &str, read: Option<i64>) -> Member {
    Member {
        id: MemberId::new(id),
        kind: MemberKind::User,
        last_read_seq: read,
    }
}

fn conversation(class: ConversationClass, members: Vec<Member>) -> ConversationView {
    ConversationView {
        id: ConversationId::new("d1"),
        kind: if class == ConversationClass::Direct {
            ConversationKind::Dm
        } else {
            ConversationKind::Channel
        },
        class,
        visibility: Visibility::Private,
        name: None,
        members,
        last_seq: 4,
        last_read_seq: 4,
        unread: 0,
        turn_budget: None,
        created_at: Utc::now(),
        access: Access::Member,
        can_refill: false,
    }
}

fn message(seq: i64, author: &str) -> MessageView {
    MessageView {
        id: ChatMessageId::new(format!("d1-{seq}")),
        conversation_id: ConversationId::new("d1"),
        seq,
        author_id: MemberId::new(author),
        author_kind: AuthorKind::User,
        body: "hello".to_owned(),
        attachments: Vec::new(),
        card: None,
        created_at: Utc::now(),
        edited_at: None,
        deleted_at: None,
    }
}

fn read_lines(c: ConversationView) -> Vec<String> {
    let mut app = signed_in();
    let directory = Directory {
        me: person("u-me"),
        people: vec![person("u-me"), person("u-ben")],
        agents: Vec::new(),
    };
    heard(&mut app, MessagesEvent::Directory(Ok(directory)));
    heard(&mut app, MessagesEvent::Listed(Ok((vec![c], 0))));
    messages::intent(&mut app, MessagesIntent::Open(RowRef("d1".to_owned())));
    app.take_effects();
    heard(
        &mut app,
        MessagesEvent::Thread {
            id: ConversationId::new("d1"),
            result: Ok(vec![
                message(1, "u-me"),
                message(2, "u-me"),
                message(3, "u-ben"),
                message(4, "u-me"),
            ]),
        },
    );
    app.members
        .messages
        .model(app.locale, false)
        .thread
        .map(|t| {
            t.messages
                .into_iter()
                .filter(|m| m.read)
                .map(|m| m.id.0)
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_direct_conversation_marks_the_newest_own_line_the_other_has_read() {
    let dm = conversation(
        ConversationClass::Direct,
        vec![member("u-me", Some(4)), member("u-ben", Some(3))],
    );
    assert_eq!(read_lines(dm), vec!["d1-2".to_owned()]);
}

#[test]
fn nothing_is_marked_unread_by_the_other_or_in_a_group() {
    let unread = conversation(
        ConversationClass::Direct,
        vec![member("u-me", Some(4)), member("u-ben", None)],
    );
    assert_eq!(read_lines(unread).len(), 0);
    let group = conversation(
        ConversationClass::Group,
        vec![
            member("u-me", Some(4)),
            member("u-ben", Some(4)),
            member("u-cy", Some(4)),
        ],
    );
    assert_eq!(read_lines(group).len(), 0);
}
