//! The Messages destination: the team's conversations from the messaging
//! member in four rail sections (groups, direct messages, agent
//! conversations, agent-only conversations) with the organisation's people
//! and agents beside them, the open thread (marked read up to its newest
//! message once shown) and its composer, the new-group form and the list of
//! public groups to join. The messaging stream keeps the unread count and
//! the open thread current while the window follows a signed-in instance.

use systemprompt_identifiers::DocumentId;
use systemprompt_messaging_wire::{
    ChannelSummary, ConversationId, ConversationKind, ConversationView, CreateConversation,
    Directory, MemberKind, MemberRef, MessageView,
};
use systemprompt_ui_views::business::{GroupProblem, MessagesIntent, ThreadProblem};
use systemprompt_ui_views::components::reference::KnownReferences;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::governance::PageLoad;

use super::super::{Effect, LiveApp, work};
use super::error::MembersError;
use super::people::PeopleState;
pub use super::messages_calls::{MessagesEffect, MessagesEvent};
pub use super::messages_compose::open_reference;
pub use super::messages_heard::heard;
use super::messages_names::{directory_people, member_of};
use super::{MemberEffect, messages_compose as compose};

#[derive(Debug, Clone)]
pub struct OpenThread {
    pub id: ConversationId,
    pub load: PageLoad,
    pub messages: Vec<MessageView>,
    pub sending: bool,
    pub failed: Option<MembersError>,
    pub view: Option<ConversationView>,
    pub problem: Option<ThreadProblem>,
    pub earlier: bool,
    pub exhausted: bool,
}

impl OpenThread {
    #[must_use]
    pub const fn new(id: ConversationId) -> Self {
        Self {
            id,
            load: PageLoad::Loading,
            messages: Vec::new(),
            sending: false,
            failed: None,
            view: None,
            problem: None,
            earlier: false,
            exhausted: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ComposeState {
    pub public: bool,
    pub agent_only: bool,
    pub invitees: Vec<MemberRef>,
    pub busy: bool,
    pub problem: Option<GroupProblem>,
    pub failed: Option<MembersError>,
}

#[derive(Debug, Clone, Default)]
pub struct BrowseState {
    pub load: PageLoad,
    pub channels: Vec<ChannelSummary>,
}

#[derive(Debug, Default)]
pub struct MessagesState {
    pub owner: Option<String>,
    pub people_load: PageLoad,
    pub leave_confirm: bool,
    pub load: PageLoad,
    pub conversations: Vec<ConversationView>,
    pub unread: u64,
    pub open: Option<OpenThread>,
    pub directory: Option<Directory>,
    pub directory_error: Option<MembersError>,
    pub browse: Option<BrowseState>,
    pub compose: Option<ComposeState>,
    pub starting: Option<MemberRef>,
    pub draft: TextEdit,
    pub group_name: TextEdit,
    pub opening: TextEdit,
    pub search: TextEdit,
    pub attachments: Vec<(DocumentId, String)>,
}

pub(super) fn push(app: &mut LiveApp, effect: MessagesEffect) {
    app.push(Effect::Members(MemberEffect::Messages(effect)));
}

fn read_with(app: &mut LiveApp, directory: bool) {
    if app.members.messages.conversations.is_empty() {
        app.members.messages.load = PageLoad::Loading;
    }
    push(app, MessagesEffect::List);
    if directory || app.members.messages.directory.is_none() {
        read_directory(app);
    }
}

pub(super) fn read_directory(app: &mut LiveApp) {
    let state = &mut app.members.messages;
    if state.directory.is_none() {
        state.people_load = PageLoad::Loading;
    }
    push(app, MessagesEffect::Directory);
}

fn owner_of(app: &LiveApp) -> Option<String> {
    app.accounts
        .active_account()
        .map(|a| format!("{:?}|{}", a.id, a.url))
}

pub fn forget(app: &mut LiveApp) {
    app.members.messages = MessagesState::default();
    app.members.people = PeopleState::default();
}

pub fn follow_account(app: &mut LiveApp) {
    let owner = owner_of(app);
    let state = &mut app.members.messages;
    if state.owner == owner {
        return;
    }
    let changed = state.owner.is_some();
    if changed {
        *state = MessagesState::default();
    }
    state.owner = owner;
    if changed {
        app.members.people = PeopleState::default();
    }
}

pub fn read(app: &mut LiveApp) {
    read_with(app, false);
}

pub(super) fn prime(app: &mut LiveApp) {
    let state = &app.members.messages;
    let list = state.conversations.is_empty() && state.load != PageLoad::Ready;
    if state.directory.is_none() {
        read_directory(app);
    }
    if list {
        push(app, MessagesEffect::List);
    }
}

#[must_use]
pub fn known_references(app: &LiveApp) -> KnownReferences {
    let state = &app.members.messages;
    let groups = state
        .conversations
        .iter()
        .filter(|c| c.kind == ConversationKind::Channel)
        .filter_map(|c| c.name.clone())
        .filter(|n| !n.is_empty())
        .collect();
    let people = state
        .directory
        .as_ref()
        .map(|d| directory_people(d).into_iter().map(|p| p.handle).collect())
        .unwrap_or_default();
    KnownReferences { groups, people }
}

pub(super) fn open(app: &mut LiveApp, id: ConversationId) {
    let state = &mut app.members.messages;
    state.compose = None;
    state.browse = None;
    state.leave_confirm = false;
    let known = state.conversations.iter().any(|c| c.id == id);
    state.open = Some(OpenThread::new(id.clone()));
    push(app, MessagesEffect::Thread(id.clone()));
    if !known {
        push(app, MessagesEffect::Conversation(id));
    }
}

fn earlier(app: &mut LiveApp) {
    let Some(thread) = app.members.messages.open.as_mut() else {
        return;
    };
    let Some(first) = thread.messages.iter().map(|m| m.seq).min() else {
        return;
    };
    if thread.earlier || thread.exhausted || first <= 1 {
        return;
    }
    thread.earlier = true;
    let id = thread.id.clone();
    push(app, MessagesEffect::Earlier { id, before: first });
}

pub fn open_conversation(app: &mut LiveApp, id: ConversationId) {
    work::open_destination(app, DestinationView::Messages);
    open(app, id);
}

fn dm_with<'a>(state: &'a MessagesState, member: &MemberRef) -> Option<&'a ConversationView> {
    let (id, kind) = match member {
        MemberRef::User(user) => (user.as_str(), MemberKind::User),
        MemberRef::Agent(name) => (name.as_str(), MemberKind::Agent),
    };
    state.conversations.iter().find(|c| {
        c.kind == ConversationKind::Dm
            && c.members
                .iter()
                .any(|m| m.kind == kind && m.id.as_str() == id)
    })
}

pub fn start_dm(app: &mut LiveApp, member: MemberRef) {
    if !work::shows(app, DestinationView::Messages) {
        work::open_destination(app, DestinationView::Messages);
    }
    if let Some(id) = dm_with(&app.members.messages, &member).map(|c| c.id.clone()) {
        open(app, id);
        return;
    }
    if app.members.messages.starting.as_ref() == Some(&member) {
        return;
    }
    app.members.messages.starting = Some(member.clone());
    push(
        app,
        MessagesEffect::Create(CreateConversation::Dm { with: member }),
    );
}

#[must_use]
pub fn people(app: &LiveApp) -> Vec<(MemberRef, String)> {
    app.members
        .messages
        .directory
        .as_ref()
        .map(|d| {
            directory_people(d)
                .into_iter()
                .map(|p| (p.member, p.name))
                .collect()
        })
        .unwrap_or_default()
}

fn send(app: &mut LiveApp) {
    let state = &mut app.members.messages;
    let body = state.draft.text.trim().to_owned();
    let Some(thread) = state.open.as_mut() else {
        return;
    };
    if body.is_empty() || thread.sending || thread.problem.is_some() {
        return;
    }
    thread.sending = true;
    thread.failed = None;
    let effect = MessagesEffect::Send {
        id: thread.id.clone(),
        body,
        attachments: state.attachments.iter().map(|(id, _)| id.clone()).collect(),
        card: None,
    };
    push(app, effect);
}

fn attach(app: &mut LiveApp) {
    let Some(open) = app.drive.open.as_ref() else {
        return;
    };
    let (id, name) = (open.id.clone(), open.name.clone());
    let held = &mut app.members.messages.attachments;
    if !held.iter().any(|(held, _)| *held == id) {
        held.push((id, name));
    }
}

pub fn intent(app: &mut LiveApp, intent: MessagesIntent) {
    tracing::debug!(surface = "messages", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        MessagesIntent::Refresh => read_with(app, true),
        MessagesIntent::Retry => match app.members.messages.open.as_ref().map(|t| t.id.clone()) {
            Some(id) => open(app, id),
            None => read(app),
        },
        MessagesIntent::Open(row) => open(app, ConversationId::new(row.0)),
        MessagesIntent::CloseThread => {
            app.members.messages.open = None;
            app.members.messages.leave_confirm = false;
            read(app);
        },
        MessagesIntent::CancelLeave => app.members.messages.leave_confirm = false,
        MessagesIntent::LoadEarlier => earlier(app),
        MessagesIntent::Send => send(app),
        MessagesIntent::AttachOpenDocument => attach(app),
        MessagesIntent::RemoveAttachment(row) => {
            app.members
                .messages
                .attachments
                .retain(|(id, _)| id.as_str() != row.0);
        },
        MessagesIntent::OpenReference(reference) => open_reference(app, reference),
        MessagesIntent::StartDm(row) => {
            if let Some(member) = member_of(&row) {
                start_dm(app, member);
            }
        },
        MessagesIntent::NewGroup => compose::begin(app),
        MessagesIntent::CancelNew => app.members.messages.compose = None,
        MessagesIntent::SetVisibility(public) => compose::set_public(app, public),
        MessagesIntent::SetAgentOnly(on) => compose::set_agent_only(app, on),
        MessagesIntent::ToggleInvite(row) => compose::toggle(app, &row),
        MessagesIntent::CreateGroup => compose::create(app),
        MessagesIntent::Browse => compose::browse(app),
        MessagesIntent::CloseBrowse => app.members.messages.browse = None,
        MessagesIntent::Join(row) => compose::join(app, ConversationId::new(row.0)),
        MessagesIntent::Leave => compose::leave(app),
        MessagesIntent::AddMember(row) => compose::add_member(app, &row),
        MessagesIntent::Continue => compose::refill(app),
        MessagesIntent::OpenCard(row) => compose::open_card(app, &row),
    }
}
