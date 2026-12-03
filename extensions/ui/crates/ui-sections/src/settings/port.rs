//! The one port a host serves for Settings: lend the section's state and
//! carry out a request. What it heard back comes in as an answer.

use super::catalogue::{
    AccountFacts, AgentCatalogue, InstanceRow, ModelCatalogue, PolicyFacts, ServerRow,
};
use super::intent::Change;
use super::look::{AboutFacts, Look, PushFacts, UpdateFacts};
use super::model::SettingsSection;
use super::problem::SettingsProblem;
use super::state::{ChoiceTicket, SettingsState};
use crate::row::RowRef;

/// What the section asks its host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsRequest {
    Read(SettingsSection),
    // Why: the page to show: a section, or the list of them.
    Show(Option<SettingsSection>),
    // Why: Back at the list, which only the host can leave.
    Leave,
    Keep {
        ticket: ChoiceTicket,
        change: Change,
    },
    Instances,
    Discover(String),
    Switch(RowRef),
    SignOut,
    AllowPush,
    NotificationSettings,
    Copy(String),
    Licences,
    Store,
}

/// The request a refusal answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAsked {
    Read(SettingsSection),
    Instances,
    Discover,
    Switch,
    SignOut,
    AllowPush,
    NotificationSettings,
    Copy,
    Licences,
    Store,
}

/// What the host heard back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsAnswer {
    Account(AccountFacts),
    Models(ModelCatalogue),
    Agents(AgentCatalogue),
    Servers(Vec<ServerRow>),
    Policy(PolicyFacts),
    Look(Look),
    Push(PushFacts),
    Update(UpdateFacts),
    About(AboutFacts),
    Instances(Vec<InstanceRow>),
    Kept(ChoiceTicket),
    // Why: a choice the host could not keep; what it replaced is put back.
    Unkept {
        ticket: ChoiceTicket,
        problem: SettingsProblem,
    },
    Switched,
    SignedOut,
    Copied,
    Refused {
        asked: SettingsAsked,
        problem: SettingsProblem,
    },
}

/// What a host does for Settings: lend the state and carry out a request.
///
/// A host may answer from inside `request` (what it already holds, or a
/// refusal), so the reducer never touches the state a request concerns after
/// asking it.
pub trait SettingsPort {
    fn settings(&mut self) -> &mut SettingsState;
    fn request(&mut self, request: SettingsRequest);
}
