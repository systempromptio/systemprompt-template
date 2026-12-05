//! The Members destination: the directory Messages reads, listed as people
//! and agents, a Message press that opens or starts the direct conversation
//! through Messages' own calls, and a selection that starts a group the
//! same way. Its states (loading, denied, offline) come from the directory's
//! read; a directory with nobody in it is ready, and says so per group.

use systemprompt_identifiers::UserId;
use systemprompt_messaging_wire::{
    AgentEntry, CreateConversation, Directory, MemberRef, Person, Visibility,
};
use systemprompt_ui_views::business::{MembersIntent, MembersLoad};
use systemprompt_ui_views::frame::work::{DestinationView, Place};
use systemprompt_ui_views::transcript::RowRef;

use super::super::members::error::MembersError;
use super::super::members::messages::{MessagesEffect, MessagesEvent};
use super::super::members::{MEMBERS_ID, MESSAGES_ID, MemberEffect, MemberEvent, entries, people};
use super::super::{Effect, Event, LiveApp, work};
use super::signed_in;

pub(super) fn effects(app: &mut LiveApp) -> Vec<MessagesEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Members(MemberEffect::Messages(m)) => Some(m),
            _ => None,
        })
        .collect()
}

pub(super) fn heard(app: &mut LiveApp, event: MessagesEvent) {
    app.on(Event::Members(MemberEvent::Messages(event)));
}

fn person(id: &str, name: &str) -> Person {
    Person {
        id: UserId::new(id),
        username: id.to_owned(),
        display_name: Some(name.to_owned()),
    }
}

pub(super) fn directory() -> Directory {
    Directory {
        me: person("u-me", "Me"),
        people: vec![
            person("u-me", "Me"),
            person("u-ada", "Ada Lovelace"),
            person("u-bo", "Bo"),
        ],
        agents: vec![AgentEntry {
            name: "scout".to_owned(),
            display_name: "Scout".to_owned(),
            description: String::new(),
        }],
    }
}

pub(super) fn opened() -> LiveApp {
    let mut app = signed_in();
    app.take_effects();
    work::open_destination(&mut app, DestinationView::Members);
    app
}

pub(super) fn model(app: &LiveApp) -> systemprompt_ui_views::business::MembersModel {
    people::model(app, app.locale, Place::Pane)
}

#[test]
fn opening_members_reads_the_conversations_and_the_directory() {
    let mut app = opened();
    assert!(work::shows(&app, DestinationView::Members));
    assert!(matches!(
        effects(&mut app).as_slice(),
        [MessagesEffect::List, MessagesEffect::Directory]
    ));
    assert_eq!(model(&app).load, MembersLoad::Loading);
}

#[test]
fn the_directory_lists_people_and_agents_apart_without_the_caller() {
    let mut app = opened();
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    let page = model(&app);
    assert_eq!(page.load, MembersLoad::Ready);
    let names = |rows: &[systemprompt_ui_views::business::DirectoryRow]| -> Vec<String> {
        rows.iter().map(|r| r.name.clone()).collect()
    };
    assert_eq!(names(&page.people), ["Ada Lovelace", "Bo"]);
    assert_eq!(names(&page.agents), ["Scout"]);
}

#[test]
fn the_search_narrows_both_groups_and_an_empty_answer_says_so() {
    let mut app = opened();
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    app.members.people.search.replace_text("sco");
    let page = model(&app);
    assert!(page.people.is_empty() && page.agents.len() == 1);
    app.members.people.search.replace_text("nobody");
    let none = model(&app);
    assert!(none.people.is_empty() && none.agents.is_empty());
    assert!(none.searching && none.load == MembersLoad::Ready);
}

#[test]
fn a_refused_or_unreachable_directory_is_denied_or_offline() {
    let mut app = opened();
    heard(
        &mut app,
        MessagesEvent::Directory(Err(MembersError::Forbidden)),
    );
    assert_eq!(model(&app).load, MembersLoad::Denied);
    heard(
        &mut app,
        MessagesEvent::Directory(Err(MembersError::Unreachable("no route".to_owned()))),
    );
    assert_eq!(model(&app).load, MembersLoad::Offline);
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    assert_eq!(model(&app).load, MembersLoad::Ready);
}

#[test]
fn message_opens_messages_and_creates_the_direct_conversation_once() {
    let mut app = opened();
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    app.take_effects();
    people::intent(
        &mut app,
        MembersIntent::Message(RowRef("user:u-ada".to_owned())),
    );
    assert!(work::shows(&app, DestinationView::Messages));
    let made = effects(&mut app);
    assert!(made.iter().any(|e| matches!(
        e,
        MessagesEffect::Create(CreateConversation::Dm { with: MemberRef::User(id) })
            if id.as_str() == "u-ada"
    )));
    people::intent(
        &mut app,
        MembersIntent::Message(RowRef("user:u-ada".to_owned())),
    );
    assert!(
        effects(&mut app)
            .iter()
            .all(|e| !matches!(e, MessagesEffect::Create(_))),
        "a second press while it opens does nothing"
    );
}

#[test]
fn an_agent_is_messaged_the_same_way() {
    let mut app = opened();
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    app.take_effects();
    people::intent(
        &mut app,
        MembersIntent::Message(RowRef("agent:scout".to_owned())),
    );
    assert!(effects(&mut app).iter().any(|e| matches!(
        e,
        MessagesEffect::Create(CreateConversation::Dm { with: MemberRef::Agent(name) })
            if name == "scout"
    )));
}

#[test]
fn the_selection_starts_a_named_group_through_messages() {
    let mut app = opened();
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    app.take_effects();
    for row in ["user:u-ada", "agent:scout", "user:u-bo", "user:u-bo"] {
        people::intent(
            &mut app,
            MembersIntent::ToggleSelect(RowRef(row.to_owned())),
        );
    }
    assert_eq!(model(&app).group.chosen, 2);
    app.members.people.group_name.replace_text("Launch-Team");
    people::intent(&mut app, MembersIntent::CreateGroup);
    assert!(work::shows(&app, DestinationView::Messages));
    let made = effects(&mut app);
    assert!(made.iter().any(|e| matches!(
        e,
        MessagesEffect::Create(CreateConversation::Channel { name, visibility, members, .. })
            if name == "launch-team"
                && *visibility == Visibility::Private
                && members.len() == 2
    )));
    assert_eq!(app.members.people.chosen.len(), 0);
}

#[test]
fn a_bad_group_name_starts_nothing_and_is_said() {
    let mut app = opened();
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    app.take_effects();
    people::intent(
        &mut app,
        MembersIntent::ToggleSelect(RowRef("user:u-ada".to_owned())),
    );
    app.members
        .people
        .group_name
        .replace_text("not a valid name!");
    people::intent(&mut app, MembersIntent::CreateGroup);
    assert_eq!(effects(&mut app).len(), 0);
    assert!(model(&app).group.bad_name);
    people::intent(&mut app, MembersIntent::ClearSelection);
    assert!(!model(&app).group.bad_name && model(&app).group.chosen == 0);
}

#[test]
fn the_sidebar_lists_members_before_messages_and_only_messages_counts() {
    let mut app = signed_in();
    app.members.messages.unread = 3;
    let listed = entries(&app);
    let ids: Vec<&str> = listed.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, [MEMBERS_ID, MESSAGES_ID]);
    assert_eq!(listed[0].count, None);
    assert_eq!(listed[1].count, Some(3));
    assert_ne!(listed[0].label, listed[1].label);
}
