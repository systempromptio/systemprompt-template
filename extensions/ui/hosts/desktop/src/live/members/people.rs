//! The Members destination: the people and agents of the signed-in
//! instance, read as the Messages directory is read, with a Message press per
//! row that opens or starts the direct conversation through Messages' own
//! calls, and a selection that starts a named group the same way. It holds
//! only what the page edits (the search, the group's name, the selection);
//! the directory itself is Messages' state.

use systemprompt_messaging_wire::MemberRef;
use systemprompt_ui_views::business::{
    DirectoryRow, GroupDraft, MembersIntent, MembersLoad, MembersModel, PartyKind,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::work::{DestinationView, Place};
use systemprompt_ui_views::governance::PageLoad;

use super::super::{LiveApp, work};
use super::error::MembersError;
use super::messages::{self, ComposeState};
use super::messages_compose::{checked_name, create};
use super::messages_names::{DirectoryEntry, directory_people, member_of, member_row};

#[derive(Debug, Default)]
pub struct PeopleState {
    pub search: TextEdit,
    pub group_name: TextEdit,
    pub chosen: Vec<MemberRef>,
    pub bad_name: bool,
}

pub fn read(app: &mut LiveApp) {
    messages::read(app);
}

// Why: Members reads only the directory; the conversations are Messages'
// and are re-listed by its own refresh.
fn refresh(app: &mut LiveApp) {
    messages::read_directory(app);
}

fn toggle(app: &mut LiveApp, member: MemberRef) {
    let chosen = &mut app.members.people.chosen;
    if let Some(at) = chosen.iter().position(|m| *m == member) {
        chosen.remove(at);
    } else {
        chosen.push(member);
    }
}

// Why: the group is made by Messages' own new-group step, so the page that
// shows the result, and any refusal of the name, is Messages'.
fn start_group(app: &mut LiveApp) {
    let people = &mut app.members.people;
    if people.chosen.is_empty() {
        return;
    }
    let Some(name) = checked_name(&people.group_name.text) else {
        people.bad_name = true;
        return;
    };
    let invitees = std::mem::take(&mut people.chosen);
    people.bad_name = false;
    people.group_name.replace_text(String::new());
    work::open_destination(app, DestinationView::Messages);
    let state = &mut app.members.messages;
    state.group_name.replace_text(name);
    state.opening.replace_text(String::new());
    state.compose = Some(ComposeState {
        invitees,
        ..ComposeState::default()
    });
    create(app);
}

pub fn intent(app: &mut LiveApp, intent: MembersIntent) {
    tracing::debug!(surface = "members", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        MembersIntent::Refresh | MembersIntent::Retry => refresh(app),
        MembersIntent::Message(row) => {
            if let Some(member) = member_of(&row) {
                messages::start_dm(app, member);
            }
        },
        MembersIntent::ToggleSelect(row) => {
            if let Some(member) = member_of(&row) {
                toggle(app, member);
            }
        },
        MembersIntent::ClearSelection => {
            app.members.people.chosen.clear();
            app.members.people.bad_name = false;
        },
        MembersIntent::CreateGroup => start_group(app),
    }
}

fn found(entry: &DirectoryEntry, search: &str) -> bool {
    search.is_empty()
        || entry.name.to_lowercase().contains(search)
        || entry.handle.to_lowercase().contains(search)
}

fn load_of(app: &LiveApp) -> MembersLoad {
    let state = &app.members.messages;
    if state.directory.is_some() {
        return MembersLoad::Ready;
    }
    match (&state.people_load, &state.directory_error) {
        (PageLoad::Failed { .. }, Some(MembersError::Forbidden)) => MembersLoad::Denied,
        (
            PageLoad::Failed { .. },
            Some(MembersError::Unreachable(_) | MembersError::NoInstance),
        ) => MembersLoad::Offline,
        (PageLoad::Failed { cause }, _) => MembersLoad::Failed {
            cause: cause.clone(),
        },
        _ => MembersLoad::Loading,
    }
}

#[must_use]
pub fn model(app: &LiveApp, locale: Locale, place: Place) -> MembersModel {
    let held = &app.members.people;
    let search = held.search.text.trim().to_lowercase();
    let entries: Vec<DirectoryEntry> = app
        .members
        .messages
        .directory
        .as_ref()
        .map(directory_people)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| found(e, &search))
        .collect();
    let rows = |kind: PartyKind| -> Vec<DirectoryRow> {
        entries
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| DirectoryRow {
                id: member_row(&e.member),
                name: e.name.clone(),
                handle: e.handle.clone(),
                kind: e.kind,
                selected: held.chosen.contains(&e.member),
            })
            .collect()
    };
    MembersModel {
        locale,
        place,
        load: load_of(app),
        searching: !search.is_empty(),
        people: rows(PartyKind::Person),
        agents: rows(PartyKind::Agent),
        opening: app.members.messages.starting.as_ref().map(member_row),
        group: GroupDraft {
            chosen: u32::try_from(held.chosen.len()).unwrap_or(u32::MAX),
            bad_name: held.bad_name,
        },
    }
}
