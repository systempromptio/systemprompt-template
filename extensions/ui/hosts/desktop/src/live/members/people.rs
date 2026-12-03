//! The Members destination: everyone the messaging member lists for this
//! account, a search, the Message action that opens (or starts) the direct
//! message in Messages, and the selection that starts a named group. It is
//! read on open, on Refresh, Retry and Search, and a page further on Load
//! more; a read that fails says why in place of the rows when none were
//! shown, offline or denied, and quietly above them when some were.

use systemprompt_ui_views::business::{GroupProblem, MembersIntent, MembersLoad};
use systemprompt_ui_views::components::theme::rune::TextEdit;

use super::super::{Effect, LiveApp};
use super::error::MembersError;
use super::ids::MemberUserId;
use super::wire_messages::ConversationView;
use super::wire_people::{Person, PersonPage};
use super::{MemberEffect, messages};

const NAME_MAX: usize = 40;

#[derive(Debug, Clone)]
pub enum PeopleEffect {
    List {
        query: String,
        cursor: Option<String>,
    },
    StartDm(MemberUserId),
    StartGroup {
        name: String,
        members: Vec<MemberUserId>,
    },
}

#[derive(Debug, Clone)]
pub enum PeopleEvent {
    Listed {
        appended: bool,
        result: Result<PersonPage, MembersError>,
    },
    Started {
        group: bool,
        result: Result<ConversationView, MembersError>,
    },
}

#[derive(Debug, Default)]
pub struct PeopleState {
    pub load: MembersLoad,
    pub members: Vec<Person>,
    pub next: Option<String>,
    pub query: String,
    pub requested: bool,
    pub selected: Vec<MemberUserId>,
    pub opening: Option<MemberUserId>,
    pub creating: bool,
    pub problem: Option<GroupProblem>,
    pub failed: Option<String>,
    pub search: TextEdit,
    pub group_name: TextEdit,
}

fn push(app: &mut LiveApp, effect: PeopleEffect) {
    app.push(Effect::Members(MemberEffect::People(effect)));
}

pub fn read(app: &mut LiveApp) {
    let state = &mut app.members.people;
    state.query = state.search.text.trim().to_owned();
    state.requested = true;
    state.failed = None;
    if state.members.is_empty() {
        state.load = MembersLoad::Loading;
    }
    let query = state.query.clone();
    push(
        app,
        PeopleEffect::List {
            query,
            cursor: None,
        },
    );
}

// Why: the directory names the authors in Messages, so the first thread
// opened reads it even when Members never was.
pub fn ensure(app: &mut LiveApp) {
    if !app.members.people.requested {
        read(app);
    }
}

// Why: the instance spells a group name the way its own rule does, so a name
// refused here would be refused there.
fn checked_name(text: &str) -> Option<String> {
    let name = text.trim().trim_start_matches('#').to_ascii_lowercase();
    let valid = (1..=NAME_MAX).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    valid.then_some(name)
}

fn message(app: &mut LiveApp, id: &MemberUserId) {
    let state = &mut app.members.people;
    let Some(member) = state.members.iter().find(|m| m.id == *id) else {
        return;
    };
    if let Some(existing) = member.dm_conversation_id.clone() {
        messages::open_conversation(app, existing);
        return;
    }
    if state.opening.is_some() {
        return;
    }
    state.opening = Some(id.clone());
    state.failed = None;
    push(app, PeopleEffect::StartDm(id.clone()));
}

fn toggle(app: &mut LiveApp, id: MemberUserId) {
    let state = &mut app.members.people;
    state.problem = None;
    if let Some(at) = state.selected.iter().position(|s| *s == id) {
        state.selected.remove(at);
    } else {
        state.selected.push(id);
    }
}

fn create_group(app: &mut LiveApp) {
    let state = &mut app.members.people;
    if state.creating {
        return;
    }
    let Some(name) = checked_name(&state.group_name.text) else {
        state.problem = Some(GroupProblem::BadName);
        return;
    };
    if state.selected.len() < 2 {
        state.problem = Some(GroupProblem::NeedsMore);
        return;
    }
    state.problem = None;
    state.failed = None;
    state.creating = true;
    let members = state.selected.clone();
    push(app, PeopleEffect::StartGroup { name, members });
}

pub fn intent(app: &mut LiveApp, intent: MembersIntent) {
    tracing::debug!(surface = "members", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        MembersIntent::Refresh | MembersIntent::Retry | MembersIntent::Search => read(app),
        MembersIntent::LoadMore => {
            let state = &app.members.people;
            if let Some(cursor) = state.next.clone() {
                let query = state.query.clone();
                push(
                    app,
                    PeopleEffect::List {
                        query,
                        cursor: Some(cursor),
                    },
                );
            }
        },
        MembersIntent::Message(row) => message(app, &MemberUserId::new(row.0)),
        MembersIntent::ToggleSelect(row) => toggle(app, MemberUserId::new(row.0)),
        MembersIntent::ClearSelection => {
            let state = &mut app.members.people;
            state.selected.clear();
            state.problem = None;
        },
        MembersIntent::CreateGroup => create_group(app),
    }
}

fn read_ended(state: &mut PeopleState, cause: &MembersError) {
    if !state.members.is_empty() {
        state.failed = Some(cause.to_string());
        return;
    }
    state.load = match cause {
        MembersError::Forbidden => MembersLoad::Denied,
        MembersError::Unreachable(_) => MembersLoad::Offline,
        other => MembersLoad::Failed {
            cause: other.to_string(),
        },
    };
}

fn listed(state: &mut PeopleState, appended: bool, result: Result<PersonPage, MembersError>) {
    match result {
        Ok(page) => {
            if appended {
                for person in page.members {
                    if !state.members.iter().any(|m| m.id == person.id) {
                        state.members.push(person);
                    }
                }
            } else {
                state.members = page.members;
            }
            state.next = page.next_cursor;
            state.failed = None;
            state.load = if state.members.is_empty() {
                MembersLoad::Empty
            } else {
                MembersLoad::Ready
            };
        },
        Err(cause) => read_ended(state, &cause),
    }
}

fn started(app: &mut LiveApp, group: bool, result: Result<ConversationView, MembersError>) {
    let state = &mut app.members.people;
    let with = state.opening.take();
    state.creating = false;
    match result {
        Ok(conversation) => {
            if group {
                state.selected.clear();
                state.group_name.replace_text(String::new());
            } else if let Some(person) =
                with.and_then(|id| state.members.iter_mut().find(|m| m.id == id))
            {
                person.dm_conversation_id = Some(conversation.id.clone());
            }
            let id = conversation.id.clone();
            messages::adopt(app, conversation);
            messages::open_conversation(app, id);
        },
        Err(cause) => state.failed = Some(cause.to_string()),
    }
}

pub fn heard(app: &mut LiveApp, event: PeopleEvent) {
    match event {
        PeopleEvent::Listed { appended, result } => {
            listed(&mut app.members.people, appended, result);
        },
        PeopleEvent::Started { group, result } => started(app, group, result),
    }
}
