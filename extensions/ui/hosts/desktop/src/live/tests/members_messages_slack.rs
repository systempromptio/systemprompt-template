//! The Slack-like Messages page: names come from the directory, a direct
//! message is reused or created, groups are created, browsed and joined,
//! the stream keeps the badge and the open thread current, and agent
//! conversations show their turns and whether the agent is answering.

use chrono::Utc;
use systemprompt_identifiers::UserId;
use systemprompt_messaging_wire::{
    Access, AgentEntry, AuthorKind, ChannelSummary, ChatMessageId, ConversationClass,
    ConversationId, ConversationKind, ConversationView, CreateConversation, Directory, Member,
    MemberId, MemberKind, MemberRef, MessageView, Person, StreamFrame, Visibility,
};
use systemprompt_ui_views::business::{GroupProblem, MessagesIntent, ThreadAccess};
use systemprompt_ui_views::transcript::RowRef;

use super::super::members::messages::{self, MessagesEffect, MessagesEvent};
use super::super::members::messages_sse::SseParser;
use super::super::members::{MESSAGES_ID, MemberEffect, MemberEvent, entries};
use super::super::{Effect, Event, LiveApp};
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

fn person(id: &str, name: &str) -> Person {
    Person {
        id: UserId::new(id),
        username: id.to_owned(),
        display_name: Some(name.to_owned()),
    }
}

fn directory() -> Directory {
    Directory {
        me: person("u-me", "Me"),
        people: vec![person("u-me", "Me"), person("u-ada", "Ada Lovelace")],
        agents: vec![AgentEntry {
            name: "scout".to_owned(),
            display_name: "Scout".to_owned(),
            description: String::new(),
        }],
    }
}

fn member(id: &str, kind: MemberKind) -> Member {
    Member {
        id: MemberId::new(id),
        kind,
    }
}

fn conversation(id: &str, class: ConversationClass, members: Vec<Member>) -> ConversationView {
    let channel = matches!(
        class,
        ConversationClass::Group | ConversationClass::AgentOnly
    );
    ConversationView {
        id: ConversationId::new(id),
        kind: if channel {
            ConversationKind::Channel
        } else {
            ConversationKind::Dm
        },
        class,
        visibility: Visibility::Private,
        name: channel.then(|| id.to_owned()),
        members,
        last_seq: 2,
        last_read_seq: 0,
        unread: 0,
        turn_budget: None,
        created_at: Utc::now(),
        access: Access::Member,
    }
}

fn message(
    conversation: &str,
    seq: i64,
    author: &str,
    kind: AuthorKind,
    body: &str,
) -> MessageView {
    MessageView {
        id: ChatMessageId::new(format!("{conversation}-{seq}")),
        conversation_id: ConversationId::new(conversation),
        seq,
        author_id: MemberId::new(author),
        author_kind: kind,
        body: body.to_owned(),
        attachments: Vec::new(),
        card: None,
        created_at: Utc::now(),
        edited_at: None,
        deleted_at: None,
    }
}

fn ready(conversations: Vec<ConversationView>) -> LiveApp {
    let mut app = signed_in();
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    heard(&mut app, MessagesEvent::Listed(Ok((conversations, 0))));
    app.take_effects();
    app
}

fn ada_dm() -> ConversationView {
    conversation(
        "d1",
        ConversationClass::Direct,
        vec![
            member("u-me", MemberKind::User),
            member("u-ada", MemberKind::User),
        ],
    )
}

fn open_thread(app: &mut LiveApp, id: &str, messages: Vec<MessageView>) {
    messages::intent(app, MessagesIntent::Open(RowRef(id.to_owned())));
    heard(
        app,
        MessagesEvent::Thread {
            id: ConversationId::new(id),
            result: Ok(messages),
        },
    );
    app.take_effects();
}

#[test]
fn names_come_from_the_directory_and_my_lines_are_mine() {
    let mut app = ready(vec![ada_dm()]);
    open_thread(
        &mut app,
        "d1",
        vec![
            message("d1", 1, "u-ada", AuthorKind::User, "hi"),
            message("d1", 2, "u-me", AuthorKind::User, "hello"),
        ],
    );
    let model = app.members.messages.model(app.locale, false);
    assert_eq!(
        model.direct.first().map(|r| r.title.as_str()),
        Some("Ada Lovelace")
    );
    assert_eq!(
        model.direct.first().map(|r| r.avatar_id.as_str()),
        Some("u-ada")
    );
    let names: Vec<&str> = model.people.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Ada Lovelace", "Scout"], "me is not listed");
    assert!(model.people.first().is_some_and(|p| p.selected));
    let thread = model.thread.unwrap_or_default();
    assert!(
        matches!(thread.messages.as_slice(), [a, b] if !a.mine && a.author == "Ada Lovelace" && b.mine && b.author == "Me")
    );
    assert_eq!(
        messages::people(&app).first(),
        Some(&(
            MemberRef::User(UserId::new("u-ada")),
            "Ada Lovelace".to_owned()
        ))
    );
}

#[test]
fn the_search_field_filters_the_people() {
    let mut app = ready(Vec::new());
    app.members.messages.search.replace_text("sco");
    let model = app.members.messages.model(app.locale, false);
    assert!(matches!(model.people.as_slice(), [p] if p.name == "Scout"));
}

#[test]
fn a_direct_message_is_reused_when_one_exists() {
    let mut app = ready(vec![ada_dm()]);
    messages::start_dm(&mut app, MemberRef::User(UserId::new("u-ada")));
    let sent = effects(&mut app);
    assert!(
        sent.iter()
            .any(|e| matches!(e, MessagesEffect::Thread(id) if id.as_str() == "d1"))
    );
    assert!(!sent.iter().any(|e| matches!(e, MessagesEffect::Create(_))));
}

#[test]
fn a_direct_message_is_created_when_none_exists_and_then_opened() {
    let mut app = ready(Vec::new());
    messages::intent(
        &mut app,
        MessagesIntent::StartDm(RowRef("user:u-ada".to_owned())),
    );
    let sent = effects(&mut app);
    assert!(sent.iter().any(|e| matches!(e, MessagesEffect::Create(CreateConversation::Dm { with: MemberRef::User(u) }) if u.as_str() == "u-ada")));
    heard(&mut app, MessagesEvent::Created(Ok(ada_dm())));
    let after = effects(&mut app);
    assert!(
        after
            .iter()
            .any(|e| matches!(e, MessagesEffect::Thread(id) if id.as_str() == "d1"))
    );
    assert!(after.iter().any(|e| matches!(e, MessagesEffect::List)));
    assert!(app.members.messages.starting.is_none());
}

#[test]
fn an_agent_dm_is_started_and_shows_the_agent_answering() {
    let mut app = ready(Vec::new());
    messages::intent(
        &mut app,
        MessagesIntent::StartDm(RowRef("agent:scout".to_owned())),
    );
    assert!(effects(&mut app).iter().any(|e| matches!(e, MessagesEffect::Create(CreateConversation::Dm { with: MemberRef::Agent(a) }) if a == "scout")));
    let dm = conversation(
        "a1",
        ConversationClass::Agent,
        vec![
            member("u-me", MemberKind::User),
            member("scout", MemberKind::Agent),
        ],
    );
    heard(&mut app, MessagesEvent::Created(Ok(dm)));
    heard(
        &mut app,
        MessagesEvent::Thread {
            id: ConversationId::new("a1"),
            result: Ok(vec![message("a1", 1, "u-me", AuthorKind::User, "plan?")]),
        },
    );
    let model = app.members.messages.model(app.locale, false);
    assert_eq!(
        model.agents.first().map(|r| r.title.as_str()),
        Some("Scout")
    );
    assert!(model.thread.as_ref().is_some_and(|t| t.thinking));
    heard(
        &mut app,
        MessagesEvent::Since {
            id: ConversationId::new("a1"),
            result: Ok(vec![message("a1", 2, "scout", AuthorKind::Agent, "here")]),
        },
    );
    let model = app.members.messages.model(app.locale, false);
    assert!(model.thread.is_some_and(|t| !t.thinking
        && t.messages.len() == 2
        && t.messages.get(1).is_some_and(|m| m.author == "Scout")));
}

#[test]
fn a_group_is_created_from_the_form() {
    let mut app = ready(Vec::new());
    messages::intent(&mut app, MessagesIntent::NewGroup);
    app.members.messages.group_name.replace_text("Not Valid!");
    messages::intent(&mut app, MessagesIntent::CreateGroup);
    assert!(effects(&mut app).is_empty());
    assert!(
        app.members
            .messages
            .model(app.locale, false)
            .compose
            .is_some_and(|c| c.problem == Some(GroupProblem::BadName) && c.failed.is_none())
    );
    app.members.messages.group_name.replace_text("#launch");
    messages::intent(&mut app, MessagesIntent::SetVisibility(true));
    messages::intent(
        &mut app,
        MessagesIntent::ToggleInvite(RowRef("user:u-ada".to_owned())),
    );
    messages::intent(&mut app, MessagesIntent::CreateGroup);
    let sent = effects(&mut app);
    assert!(sent.iter().any(|e| matches!(e, MessagesEffect::Create(CreateConversation::Channel { name, visibility: Visibility::Public, members, .. }) if name == "launch" && members.len() == 1)));
    let group = conversation(
        "launch",
        ConversationClass::Group,
        vec![member("u-me", MemberKind::User)],
    );
    heard(&mut app, MessagesEvent::Created(Ok(group)));
    assert!(app.members.messages.compose.is_none());
    assert!(
        app.members
            .messages
            .open
            .as_ref()
            .is_some_and(|t| t.id.as_str() == "launch")
    );
}

#[test]
fn an_agent_only_conversation_invites_agents_only() {
    let mut app = ready(Vec::new());
    messages::intent(&mut app, MessagesIntent::NewGroup);
    messages::intent(
        &mut app,
        MessagesIntent::ToggleInvite(RowRef("user:u-ada".to_owned())),
    );
    messages::intent(&mut app, MessagesIntent::SetAgentOnly(true));
    messages::intent(
        &mut app,
        MessagesIntent::ToggleInvite(RowRef("user:u-ada".to_owned())),
    );
    app.members.messages.group_name.replace_text("bots");
    messages::intent(&mut app, MessagesIntent::CreateGroup);
    assert!(
        effects(&mut app)
            .iter()
            .all(|e| !matches!(e, MessagesEffect::Create(_))),
        "no agent invited yet"
    );
    messages::intent(
        &mut app,
        MessagesIntent::ToggleInvite(RowRef("agent:scout".to_owned())),
    );
    let compose = app
        .members
        .messages
        .model(app.locale, false)
        .compose
        .unwrap_or_default();
    assert!(compose.invitees.iter().all(|i| i.handle == "scout"));
    assert_eq!(compose.problem, Some(GroupProblem::NeedsAgent));
    app.members
        .messages
        .opening
        .replace_text("  Plan the launch week.  ");
    messages::intent(&mut app, MessagesIntent::CreateGroup);
    assert!(effects(&mut app).iter().any(|e| matches!(e, MessagesEffect::Create(CreateConversation::Channel { visibility: Visibility::Public, members, opening: Some(opening), .. }) if members.as_slice() == [MemberRef::Agent("scout".to_owned())] && opening == "Plan the launch week.")));
}

#[test]
fn a_public_group_is_browsed_and_joined() {
    let mut app = ready(Vec::new());
    messages::intent(&mut app, MessagesIntent::Browse);
    assert!(matches!(
        effects(&mut app).as_slice(),
        [MessagesEffect::Browse]
    ));
    let channel = ChannelSummary {
        id: ConversationId::new("g1"),
        name: "general".to_owned(),
        member_count: 4,
        joined: false,
    };
    heard(&mut app, MessagesEvent::Browsed(Ok(vec![channel])));
    let browse = app
        .members
        .messages
        .model(app.locale, false)
        .browse
        .unwrap_or_default();
    assert!(
        matches!(browse.groups.as_slice(), [g] if g.name == "#general" && g.members == 4 && !g.joined)
    );
    messages::intent(&mut app, MessagesIntent::Join(RowRef("g1".to_owned())));
    assert!(
        matches!(effects(&mut app).as_slice(), [MessagesEffect::Join(id)] if id.as_str() == "g1")
    );
    heard(
        &mut app,
        MessagesEvent::Joined {
            id: ConversationId::new("g1"),
            result: Ok(()),
        },
    );
    let after = effects(&mut app);
    assert!(after.iter().any(|e| matches!(e, MessagesEffect::List)));
    assert!(
        after
            .iter()
            .any(|e| matches!(e, MessagesEffect::Thread(id) if id.as_str() == "g1"))
    );
}

#[test]
fn a_reader_sees_a_reader_thread_and_leaving_uses_my_id() {
    let mut group = conversation(
        "g2",
        ConversationClass::Group,
        vec![member("u-ada", MemberKind::User)],
    );
    group.access = Access::Reader;
    group.visibility = Visibility::Public;
    let mut app = ready(vec![group]);
    open_thread(&mut app, "g2", Vec::new());
    let thread = app
        .members
        .messages
        .model(app.locale, false)
        .thread
        .unwrap_or_default();
    assert_eq!(thread.access, ThreadAccess::Reader);
    assert!(thread.public);
    messages::intent(&mut app, MessagesIntent::Leave);
    assert!(
        matches!(effects(&mut app).as_slice(), [MessagesEffect::Leave { user, .. }] if user.as_str() == "u-me")
    );
}

#[test]
fn continue_refills_an_agent_only_conversation() {
    let mut bots = conversation(
        "bots",
        ConversationClass::AgentOnly,
        vec![member("scout", MemberKind::Agent)],
    );
    bots.turn_budget = Some(0);
    let mut app = ready(vec![bots]);
    open_thread(&mut app, "bots", Vec::new());
    let model = app.members.messages.model(app.locale, false);
    assert_eq!(model.agent_conversations.len(), 1);
    assert!(
        model
            .thread
            .and_then(|t| t.turns)
            .is_some_and(|t| t.spent && t.left == 0)
    );
    messages::intent(&mut app, MessagesIntent::Continue);
    assert!(
        matches!(effects(&mut app).as_slice(), [MessagesEffect::Refill(id)] if id.as_str() == "bots")
    );
}

#[test]
fn stream_frames_keep_the_badge_and_the_open_thread_current() {
    let mut app = ready(vec![ada_dm()]);
    heard(
        &mut app,
        MessagesEvent::Stream(StreamFrame::Ready { unread: 3 }),
    );
    assert!(
        entries(&app)
            .into_iter()
            .any(|d| d.id == MESSAGES_ID && d.count == Some(3))
    );
    heard(
        &mut app,
        MessagesEvent::Stream(StreamFrame::Conversation(ConversationId::new("d1"))),
    );
    assert!(
        matches!(effects(&mut app).as_slice(), [MessagesEffect::List]),
        "not open: only the list"
    );
    open_thread(
        &mut app,
        "d1",
        vec![message("d1", 2, "u-ada", AuthorKind::User, "hi")],
    );
    heard(
        &mut app,
        MessagesEvent::Stream(StreamFrame::Conversation(ConversationId::new("d1"))),
    );
    assert!(matches!(
        effects(&mut app).as_slice(),
        [MessagesEffect::List, MessagesEffect::Since { after: 2, .. }]
    ));
    heard(
        &mut app,
        MessagesEvent::Since {
            id: ConversationId::new("d1"),
            result: Ok(vec![message("d1", 3, "u-ada", AuthorKind::User, "again")]),
        },
    );
    assert!(matches!(
        effects(&mut app).as_slice(),
        [MessagesEffect::MarkRead { seq: 3, .. }]
    ));
    heard(&mut app, MessagesEvent::Stream(StreamFrame::Resync));
    assert!(
        matches!(effects(&mut app).as_slice(), [MessagesEffect::List, MessagesEffect::Thread(id)] if id.as_str() == "d1")
    );
}

#[test]
fn server_sent_events_are_read_across_chunks() {
    let mut parser = SseParser::default();
    let first = parser.feed(b": keep-alive\n\nevent: ready\ndata: {\"unread\":2}\n\nevent: conv");
    assert!(matches!(first.as_deref(), Ok([(e, d)]) if e == "ready" && d == "{\"unread\":2}"));
    let second = parser.feed(b"ersation\r\ndata: k1\r\n\r\n");
    let frames: Vec<StreamFrame> = second
        .unwrap_or_default()
        .iter()
        .filter_map(|(e, d)| StreamFrame::try_from((e.as_str(), d.as_str())).ok())
        .collect();
    assert_eq!(
        frames,
        [StreamFrame::Conversation(ConversationId::new("k1"))]
    );
}
