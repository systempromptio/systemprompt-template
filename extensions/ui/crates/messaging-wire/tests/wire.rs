//! The wire shapes the server emits today still parse, and the new shapes
//! round-trip.

use systemprompt_messaging_wire::{
    Access, AddMember, AuthorKind, ConversationClass, ConversationKind, ConversationView,
    CreateConversation, Member, MemberId, MemberKind, MemberRef, MessageView, StreamFrame,
    Visibility,
};

#[test]
fn a_conversation_from_a_server_without_agents_parses() {
    let json = r#"{"id":"k1","kind":"channel","name":"sales","members":["u1","u2"],
        "last_seq":3,"last_read_seq":1,"unread":2,"created_at":"2026-12-03T10:00:00Z"}"#;
    let view: Result<ConversationView, _> = serde_json::from_str(json);
    assert!(view.is_ok_and(|v| v.kind == ConversationKind::Channel
        && v.class == ConversationClass::Group
        && v.visibility == Visibility::Private
        && v.access == Access::Member
        && v.members.len() == 2
        && !v.can_refill
        && v.members.iter().all(|m| m.kind == MemberKind::User)));
}

#[test]
fn a_message_from_a_server_without_agents_parses() {
    let json = r#"{"id":"m1","conversation_id":"k1","seq":1,"author_id":"u1","body":"hi",
        "attachments":[],"created_at":"2026-12-03T10:00:00Z","edited_at":null,"deleted_at":null}"#;
    let message: Result<MessageView, _> = serde_json::from_str(json);
    assert!(message.is_ok_and(|m| m.author_kind == AuthorKind::User && m.card.is_none()));
}

#[test]
fn a_bare_user_id_still_names_a_person() {
    let dm: Result<CreateConversation, _> = serde_json::from_str(r#"{"kind":"dm","with":"u2"}"#);
    assert!(dm.is_ok_and(|c| matches!(
        c,
        CreateConversation::Dm {
            with: MemberRef::User(_)
        }
    )));
    let add: Result<AddMember, _> = serde_json::from_str(r#"{"user_id":"u2"}"#);
    assert!(add.is_ok_and(|a| matches!(a.member, MemberRef::User(_))));
}

#[test]
fn an_agent_reference_round_trips() {
    let add = AddMember {
        member: MemberRef::Agent("associate_agent".to_owned()),
    };
    let json = serde_json::to_string(&add).unwrap_or_default();
    assert_eq!(
        json,
        r#"{"member":{"kind":"agent","id":"associate_agent"}}"#
    );
    let back: Result<AddMember, _> = serde_json::from_str(&json);
    assert!(back.is_ok_and(|b| b == add));
}

#[test]
fn stream_frames_parse_as_the_server_sends_them() {
    assert_eq!(
        StreamFrame::try_from(("ready", r#"{"unread":4}"#)),
        Ok(StreamFrame::Ready { unread: 4 })
    );
    assert!(matches!(
        StreamFrame::try_from(("conversation", "k1")),
        Ok(StreamFrame::Conversation(id)) if id.as_str() == "k1"
    ));
    assert_eq!(
        StreamFrame::try_from(("resync", "{}")),
        Ok(StreamFrame::Resync)
    );
    assert!(StreamFrame::try_from(("other", "")).is_err());
}

#[test]
fn a_channel_request_is_not_agent_only_unless_asked() {
    let plain: Result<CreateConversation, _> = serde_json::from_str(
        r#"{"kind":"channel","name":"ops","members":[{"kind":"agent","id":"scout"}]}"#,
    );
    assert!(plain.is_ok_and(|c| matches!(
        c,
        CreateConversation::Channel {
            agent_only: false,
            ..
        }
    )));
    let asked: Result<CreateConversation, _> =
        serde_json::from_str(r#"{"kind":"channel","name":"ops","agent_only":true}"#);
    assert!(asked.is_ok_and(|c| matches!(
        c,
        CreateConversation::Channel {
            agent_only: true,
            ..
        }
    )));
}

#[test]
fn a_member_read_position_is_optional_on_the_wire() {
    let unread = Member {
        id: MemberId::new("u1"),
        kind: MemberKind::User,
        last_read_seq: None,
    };
    assert_eq!(
        serde_json::to_string(&unread).unwrap_or_default(),
        r#"{"id":"u1","kind":"user"}"#
    );
    let read: Result<Member, _> =
        serde_json::from_str(r#"{"id":"u2","kind":"user","last_read_seq":7}"#);
    assert!(read.is_ok_and(|m| m.last_read_seq == Some(7)));
    let old: Result<Member, _> = serde_json::from_str(r#"{"id":"u3","kind":"user"}"#);
    assert!(old.is_ok_and(|m| m.last_read_seq.is_none()));
}
