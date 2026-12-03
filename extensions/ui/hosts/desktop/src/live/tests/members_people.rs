//! The Members destination: the directory is read on open and says why when
//! it cannot be, a search and a further page go back to the instance, Message
//! reuses the direct message that exists or starts one, a selection starts a
//! named group, and Messages draws each conversation and line for the kind of
//! sender, with the directory's names.

use systemprompt_ui_views::business::{
    AuthorKind as LineKind, ConversationMode, MembersIntent, MembersLoad, MessagesIntent,
};
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::transcript::RowRef;

use super::super::members::error::MembersError;
use super::super::members::ids::{ChatMessageId, ConversationId, MemberUserId};
use super::super::members::messages::{self, MessagesEffect};
use super::super::members::palette::{palette_entries, run_palette};
use super::super::members::people::{self, PeopleEffect, PeopleEvent};
use super::super::members::people_run::refused;
use super::super::members::wire_messages::{AuthorKind, ConversationView, MessageView, Mode};
use super::super::members::wire_people::{Person, PersonKind, PersonPage};
use super::super::members::{MEMBERS_ID, MESSAGES_ID, MemberEffect, MemberEvent, entries};
use super::super::{Effect, Event, LiveApp, work};
use super::signed_in;

fn effects(app: &mut LiveApp) -> Vec<PeopleEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Members(MemberEffect::People(p)) => Some(p),
            _ => None,
        })
        .collect()
}

fn thread_effects(app: &mut LiveApp) -> Vec<ConversationId> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Members(MemberEffect::Messages(MessagesEffect::Thread(id))) => Some(id),
            _ => None,
        })
        .collect()
}

fn heard(app: &mut LiveApp, event: PeopleEvent) {
    app.on(Event::Members(MemberEvent::People(event)));
}

fn person(id: &str, name: Option<&str>, dm: Option<&str>) -> Person {
    Person {
        id: MemberUserId::new(id),
        username: format!("{id}-login"),
        display_name: name.map(str::to_owned),
        kind: PersonKind::Person,
        dm_conversation_id: dm.map(ConversationId::new),
    }
}

fn page(members: Vec<Person>, next: Option<&str>) -> PersonPage {
    PersonPage {
        members,
        next_cursor: next.map(str::to_owned),
    }
}

fn listed(app: &mut LiveApp, members: Vec<Person>) {
    heard(
        app,
        PeopleEvent::Listed {
            appended: false,
            result: Ok(page(members, None)),
        },
    );
}

fn conversation(id: &str, mode: Mode, members: &[&str]) -> ConversationView {
    ConversationView {
        id: ConversationId::new(id),
        kind: "dm".to_owned(),
        name: None,
        members: members.iter().map(|m| MemberUserId::new(*m)).collect(),
        last_seq: 0,
        unread: 0,
        mode,
    }
}

fn directory() -> Vec<Person> {
    vec![
        person("u1", Some("Ana"), Some("k1")),
        person("u2", Some("Ben"), None),
        person("u3", None, None),
    ]
}

#[test]
fn members_sit_after_the_other_sections_and_before_messages_in_the_sidebar() {
    let app = signed_in();
    let ids: Vec<String> = app.destinations().into_iter().map(|d| d.id).collect();
    let members = ids.iter().position(|id| id == MEMBERS_ID);
    let messages = ids.iter().position(|id| id == MESSAGES_ID);
    assert!(members.is_some() && messages.is_some());
    assert_eq!(members.map(|m| m + 1), messages);
    let row = entries(&app).into_iter().find(|d| d.id == MEMBERS_ID);
    assert!(row.is_some_and(|d| d.count.is_none()));
}

#[test]
fn opening_members_reads_the_directory_and_each_answer_is_its_state() {
    let mut app = signed_in();
    work::open_destination(&mut app, DestinationView::Members);
    assert!(matches!(
        effects(&mut app).as_slice(),
        [PeopleEffect::List { query, cursor: None }] if query.is_empty()
    ));
    assert_eq!(app.members.people.load, MembersLoad::Loading);
    listed(&mut app, Vec::new());
    assert_eq!(app.members.people.load, MembersLoad::Empty);
    let cases = [
        (MembersError::Forbidden, MembersLoad::Denied),
        (
            MembersError::Unreachable("down".to_owned()),
            MembersLoad::Offline,
        ),
    ];
    for (cause, want) in cases {
        let mut fresh = signed_in();
        heard(
            &mut fresh,
            PeopleEvent::Listed {
                appended: false,
                result: Err(cause),
            },
        );
        assert_eq!(fresh.members.people.load, want);
    }
    listed(&mut app, directory());
    assert_eq!(app.members.people.load, MembersLoad::Ready);
    heard(
        &mut app,
        PeopleEvent::Listed {
            appended: false,
            result: Err(MembersError::Unreachable("down".to_owned())),
        },
    );
    assert_eq!(app.members.people.load, MembersLoad::Ready, "rows stay");
    assert!(app.members.people.failed.is_some());
}

#[test]
fn a_search_and_a_further_page_go_back_to_the_instance() {
    let mut app = signed_in();
    app.members.people.search.replace_text("  an ");
    people::intent(&mut app, MembersIntent::Search);
    assert!(matches!(
        effects(&mut app).as_slice(),
        [PeopleEffect::List { query, .. }] if query == "an"
    ));
    heard(
        &mut app,
        PeopleEvent::Listed {
            appended: false,
            result: Ok(page(directory(), Some("50"))),
        },
    );
    people::intent(&mut app, MembersIntent::LoadMore);
    assert!(matches!(
        effects(&mut app).as_slice(),
        [PeopleEffect::List { query, cursor: Some(c) }] if query == "an" && c == "50"
    ));
    heard(
        &mut app,
        PeopleEvent::Listed {
            appended: true,
            result: Ok(page(
                vec![person("u3", None, None), person("u4", None, None)],
                None,
            )),
        },
    );
    assert_eq!(
        app.members.people.members.len(),
        4,
        "u3 is not listed twice"
    );
    assert!(app.members.people.next.is_none());
    people::intent(&mut app, MembersIntent::LoadMore);
    assert!(effects(&mut app).is_empty(), "nothing further to read");
}

#[test]
fn message_reuses_the_direct_message_that_exists() {
    let mut app = signed_in();
    listed(&mut app, directory());
    let _ = app.take_effects();
    people::intent(&mut app, MembersIntent::Message(RowRef("u1".to_owned())));
    assert!(work::shows(&app, DestinationView::Messages));
    assert_eq!(
        app.members.messages.open.as_ref().map(|t| t.id.as_str()),
        Some("k1")
    );
    let taken = app.take_effects();
    assert!(!taken.iter().any(|e| matches!(
        e,
        Effect::Members(MemberEffect::People(PeopleEffect::StartDm(_)))
    )));
    assert!(taken.iter().any(|e| matches!(
        e,
        Effect::Members(MemberEffect::Messages(MessagesEffect::Thread(id))) if id.as_str() == "k1"
    )));
}

#[test]
fn message_creates_the_direct_message_once_and_then_reuses_it() {
    let mut app = signed_in();
    listed(&mut app, directory());
    let _ = app.take_effects();
    people::intent(&mut app, MembersIntent::Message(RowRef("u2".to_owned())));
    assert!(matches!(
        effects(&mut app).as_slice(),
        [PeopleEffect::StartDm(id)] if id.as_str() == "u2"
    ));
    people::intent(&mut app, MembersIntent::Message(RowRef("u3".to_owned())));
    assert!(effects(&mut app).is_empty(), "one opens at a time");
    heard(
        &mut app,
        PeopleEvent::Started {
            group: false,
            result: Ok(conversation("k9", Mode::H2h, &["u0", "u2"])),
        },
    );
    assert_eq!(thread_effects(&mut app), [ConversationId::new("k9")]);
    assert!(
        app.members
            .messages
            .conversations
            .iter()
            .any(|c| c.id.as_str() == "k9")
    );
    assert!(work::shows(&app, DestinationView::Messages));
    people::intent(&mut app, MembersIntent::Message(RowRef("u2".to_owned())));
    assert!(
        app.members.people.opening.is_none(),
        "no second direct message starts"
    );
    assert_eq!(thread_effects(&mut app), [ConversationId::new("k9")]);
}

#[test]
fn a_direct_message_that_could_not_open_says_why_and_frees_the_row() {
    let mut app = signed_in();
    listed(&mut app, directory());
    people::intent(&mut app, MembersIntent::Message(RowRef("u2".to_owned())));
    heard(
        &mut app,
        PeopleEvent::Started {
            group: false,
            result: Err(MembersError::Refused(
                "a direct message needs another person".to_owned(),
            )),
        },
    );
    assert!(app.members.people.opening.is_none());
    assert!(
        app.members
            .people
            .failed
            .as_deref()
            .is_some_and(|f| f.contains("another person"))
    );
    assert!(!work::shows(&app, DestinationView::Messages));
}

#[test]
fn a_group_needs_a_name_and_two_members_then_opens_as_a_thread() {
    let mut app = signed_in();
    listed(&mut app, directory());
    let _ = app.take_effects();
    let pick = |app: &mut LiveApp, id: &str| {
        people::intent(app, MembersIntent::ToggleSelect(RowRef(id.to_owned())));
    };
    pick(&mut app, "u1");
    people::intent(&mut app, MembersIntent::CreateGroup);
    assert!(app.members.people.problem.is_some());
    assert!(effects(&mut app).is_empty());
    app.members.people.group_name.replace_text("Sales Team");
    pick(&mut app, "u2");
    people::intent(&mut app, MembersIntent::CreateGroup);
    assert!(effects(&mut app).is_empty(), "a space is not a valid name");
    app.members.people.group_name.replace_text("#Sales");
    pick(&mut app, "u2");
    people::intent(&mut app, MembersIntent::CreateGroup);
    assert!(
        effects(&mut app).is_empty(),
        "one member is a direct message"
    );
    pick(&mut app, "u2");
    people::intent(&mut app, MembersIntent::CreateGroup);
    assert!(matches!(
        effects(&mut app).as_slice(),
        [PeopleEffect::StartGroup { name, members }] if name == "sales" && members.len() == 2
    ));
    people::intent(&mut app, MembersIntent::CreateGroup);
    assert!(effects(&mut app).is_empty(), "one start in flight");
    let mut group = conversation("k7", Mode::H2h, &["u1", "u2"]);
    group.name = Some("sales".to_owned());
    heard(
        &mut app,
        PeopleEvent::Started {
            group: true,
            result: Ok(group),
        },
    );
    assert!(app.members.people.selected.is_empty());
    assert!(app.members.people.group_name.text.is_empty());
    assert_eq!(thread_effects(&mut app), [ConversationId::new("k7")]);
    people::intent(&mut app, MembersIntent::ClearSelection);
    assert!(app.members.people.problem.is_none());
}

#[test]
fn the_palette_offers_members_entries_only_while_the_page_is_open() {
    let mut app = signed_in();
    assert!(palette_entries(&app).is_empty());
    work::open_destination(&mut app, DestinationView::Members);
    listed(&mut app, directory());
    let _ = app.take_effects();
    let offered = palette_entries(&app);
    assert!(offered.len() >= 8, "every intent has its entry");
    assert!(offered.iter().all(|e| e.id.starts_with("Members:")));
    let message = offered.iter().find(|e| e.label.contains("Message"));
    assert!(message.is_some_and(|e| run_palette(&mut app, &e.id)));
    assert!(
        work::shows(&app, DestinationView::Messages),
        "the first member's dm opens"
    );
}

#[test]
fn with_no_instance_every_effect_answers_so() {
    let none = MembersError::NoInstance;
    assert!(matches!(
        refused(
            PeopleEffect::List {
                query: String::new(),
                cursor: None
            },
            none.clone()
        ),
        PeopleEvent::Listed {
            appended: false,
            result: Err(_)
        }
    ));
    assert!(matches!(
        refused(PeopleEffect::StartDm(MemberUserId::new("u1")), none.clone()),
        PeopleEvent::Started {
            group: false,
            result: Err(_)
        }
    ));
    assert!(matches!(
        refused(
            PeopleEffect::StartGroup {
                name: "x".to_owned(),
                members: Vec::new()
            },
            none
        ),
        PeopleEvent::Started {
            group: true,
            result: Err(_)
        }
    ));
}

#[test]
fn the_instance_s_answers_parse_with_the_fields_older_ones_leave_out() {
    let page: Result<PersonPage, _> = serde_json::from_str(
        r#"{"members":[{"id":"u1","username":"ana","display_name":"Ana","kind":"anonymous","dm_conversation_id":"k1"},{"id":"u2","username":"ben"}],"next_cursor":"50"}"#,
    );
    let page = page.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(page.members[0].kind, PersonKind::Anonymous);
    assert_eq!(page.members[1].kind, PersonKind::Person);
    assert_eq!(page.members[1].name(), "ben");
    let thread: Result<ConversationView, _> = serde_json::from_str(
        r#"{"id":"k1","kind":"channel","members":["u1"],"last_seq":1,"unread":0,"mode":"a2a"}"#,
    );
    assert_eq!(thread.map(|c| c.mode).ok(), Some(Mode::A2a));
    let old: Result<ConversationView, _> = serde_json::from_str(
        r#"{"id":"k1","kind":"channel","members":[],"last_seq":1,"unread":0}"#,
    );
    assert_eq!(old.map(|c| c.mode).ok(), Some(Mode::H2h));
    let line: Result<MessageView, _> = serde_json::from_str(
        r#"{"id":"m1","seq":1,"author_id":"u1","author_kind":"agent","agent_label":"scribe","body":"hi","created_at":"2026-12-03T09:00:00Z"}"#,
    );
    assert_eq!(line.map(|m| m.author_kind).ok(), Some(AuthorKind::Agent));
}

#[test]
fn messages_draws_each_conversation_and_line_for_its_sender_with_the_directory_names() {
    let mut app = signed_in();
    listed(&mut app, directory());
    let mut machine = conversation("k2", Mode::A2a, &["u1", "u2"]);
    machine.kind = "channel".to_owned();
    messages::heard(
        &mut app,
        messages::MessagesEvent::Listed(Ok((
            vec![conversation("k1", Mode::H2h, &["u1", "u2"]), machine],
            0,
        ))),
    );
    let model = app
        .members
        .messages
        .model(app.locale, false, &app.members.people.members);
    assert_eq!(model.conversations[0].title, "Ana, Ben");
    assert_eq!(model.conversations[0].mode, ConversationMode::H2h);
    assert_eq!(model.conversations[1].mode, ConversationMode::A2a);
    messages::intent(&mut app, MessagesIntent::Open(RowRef("k1".to_owned())));
    let agent = MessageView {
        id: ChatMessageId::new("m1"),
        seq: 1,
        author_id: MemberUserId::new("u1"),
        author_kind: AuthorKind::Agent,
        agent_label: Some("scribe".to_owned()),
        body: "drafted".to_owned(),
        attachments: Vec::new(),
        created_at: chrono::Utc::now(),
        edited_at: None,
        deleted_at: None,
    };
    let own = MessageView {
        id: ChatMessageId::new("m2"),
        author_kind: AuthorKind::Person,
        agent_label: None,
        seq: 2,
        ..agent.clone()
    };
    messages::heard(
        &mut app,
        messages::MessagesEvent::Thread {
            id: ConversationId::new("k1"),
            result: Ok(vec![agent, own]),
        },
    );
    let held = &app.members.people.members;
    let thread = app.members.messages.model(app.locale, false, held).thread;
    let lines = thread.map(|t| t.messages).unwrap_or_default();
    assert_eq!(lines[0].author_kind, LineKind::Agent);
    assert_eq!(
        (lines[0].author.as_str(), lines[0].agent.as_deref()),
        ("Ana", Some("scribe"))
    );
    assert_eq!(lines[1].author_kind, LineKind::Person);
    assert!(lines[1].agent.is_none());
}

#[test]
fn toggling_the_earlier_lines_of_an_agents_only_thread_holds_until_another_thread_opens() {
    let mut app = signed_in();
    messages::intent(&mut app, MessagesIntent::Open(RowRef("k2".to_owned())));
    messages::intent(&mut app, MessagesIntent::ToggleEarlier);
    assert!(app.members.messages.earlier_shown);
    messages::intent(&mut app, MessagesIntent::Open(RowRef("k3".to_owned())));
    assert!(!app.members.messages.earlier_shown);
}
