use chrono::Utc;
use systemprompt_identifiers::UserId;
use systemprompt_messaging_wire::{
    Access, AgentEntry, ConversationClass, ConversationId, ConversationKind, ConversationView,
    CreateConversation, Directory, Member, MemberId, MemberKind, MemberRef, Person, StreamFrame,
    Visibility,
};
use systemprompt_ui_views::business::MessagesIntent;
use systemprompt_ui_views::components::reference::Reference;
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::notifications::NotificationIntent;
use systemprompt_ui_views::transcript::TranscriptIntent;

use super::super::destinations::{drive, notifications};
use super::super::members::messages::{self, MessagesEffect, MessagesEvent};
use super::super::members::{MemberEffect, MemberEvent};
use super::super::{Effect, Event, LiveApp, intents};
use super::signed_in;

fn effects(app: &mut LiveApp) -> Vec<MessagesEffect> {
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

fn person(id: &str) -> Person {
    Person {
        id: UserId::new(id),
        username: id.to_owned(),
        display_name: None,
    }
}

fn directory() -> Directory {
    Directory {
        me: person("u-me"),
        people: vec![person("u-me"), person("ada")],
        agents: vec![AgentEntry {
            name: "scout".to_owned(),
            display_name: "Scout".to_owned(),
            description: String::new(),
        }],
    }
}

fn member(id: &str) -> Member {
    Member {
        id: MemberId::new(id),
        kind: MemberKind::User,
        last_read_seq: None,
    }
}

fn conversation(id: &str, kind: ConversationKind, name: Option<&str>) -> ConversationView {
    ConversationView {
        id: ConversationId::new(id),
        kind,
        class: if kind == ConversationKind::Channel {
            ConversationClass::Group
        } else {
            ConversationClass::Direct
        },
        visibility: Visibility::Private,
        name: name.map(str::to_owned),
        members: vec![member("u-me"), member("ada")],
        last_seq: 0,
        last_read_seq: 0,
        unread: 0,
        turn_budget: None,
        created_at: Utc::now(),
        access: Access::Member,
        can_refill: false,
    }
}

fn ready() -> LiveApp {
    let mut app = signed_in();
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    heard(
        &mut app,
        MessagesEvent::Listed(Ok((
            vec![
                conversation("g1", ConversationKind::Channel, Some("sales")),
                conversation("d1", ConversationKind::Dm, None),
            ],
            0,
        ))),
    );
    app.take_effects();
    app
}

fn opened(effects: &[MessagesEffect], id: &str) -> bool {
    effects
        .iter()
        .any(|e| matches!(e, MessagesEffect::Thread(t) if t.as_str() == id))
}

#[test]
fn the_first_stream_frame_reads_the_directory_and_the_list_once() {
    let mut app = signed_in();
    heard(
        &mut app,
        MessagesEvent::Stream(StreamFrame::Ready { unread: 1 }),
    );
    let first = effects(&mut app);
    assert!(first.iter().any(|e| matches!(e, MessagesEffect::Directory)));
    assert!(first.iter().any(|e| matches!(e, MessagesEffect::List)));
    let mut app = ready();
    heard(
        &mut app,
        MessagesEvent::Stream(StreamFrame::Ready { unread: 1 }),
    );
    assert!(effects(&mut app).is_empty(), "loaded: nothing more to read");
}

#[test]
fn the_known_references_are_the_groups_and_the_handles() {
    let app = ready();
    let known = messages::known_references(&app);
    assert_eq!(known.groups, vec!["sales".to_owned()]);
    assert!(known.people.contains(&"ada".to_owned()));
    assert!(known.people.contains(&"scout".to_owned()));
    assert!(!known.people.contains(&"u-me".to_owned()));
}

#[test]
fn a_reference_in_the_transcript_opens_the_group() {
    let mut app = ready();
    intents::transcript(
        &mut app,
        TranscriptIntent::OpenReference(Reference::Group("sales".to_owned())),
    );
    assert!(opened(&effects(&mut app), "g1"));
}

#[test]
fn a_reference_in_a_comment_opens_the_direct_message() {
    let mut app = ready();
    drive::intent(
        &mut app,
        DriveIntent::OpenReference(Reference::Person("ada".to_owned())),
    );
    assert!(opened(&effects(&mut app), "d1"));
}

#[test]
fn a_reference_in_a_notification_starts_a_direct_message_with_an_agent() {
    let mut app = ready();
    notifications::intent(
        &mut app,
        NotificationIntent::OpenReference(Reference::Person("scout".to_owned())),
    );
    assert!(effects(&mut app).iter().any(|e| matches!(
        e,
        MessagesEffect::Create(CreateConversation::Dm { with: MemberRef::Agent(name) }) if name == "scout"
    )));
}

#[test]
fn a_reference_in_a_message_line_opens_the_group() {
    let mut app = ready();
    messages::intent(
        &mut app,
        MessagesIntent::OpenReference(Reference::Group("sales".to_owned())),
    );
    assert!(opened(&effects(&mut app), "g1"));
}
