//! Settings as one window or one phone holds it: each page's facts as last
//! read, the page and the sheet shown, and every choice drawn before the
//! host has kept it.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::catalogue::{
    AccountFacts, AgentCatalogue, InstanceRow, ModelCatalogue, PolicyFacts, ServerRow,
};
use super::intent::Change;
use super::look::{AboutFacts, Look, PushFacts, UpdateFacts};
use super::model::{Device, SettingsSection};
use super::problem::{SettingsNotice, SettingsProblem};
use crate::row::RowRef;

/// One choice on its way to the host, so its answer finds what it changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChoiceTicket(u64);

/// A choice drawn before the host has kept it, with what to put back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingChoice {
    pub ticket: ChoiceTicket,
    pub undo: Change,
}

/// What a page holds of its facts: nothing yet, a read on its way, the
/// facts, or why the host could not give them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Held<T> {
    #[default]
    Unread,
    Reading,
    Ready(T),
    Refused(SettingsProblem),
}

impl<T> Held<T> {
    #[must_use]
    pub const fn ready(&self) -> Option<&T> {
        match self {
            Self::Ready(facts) => Some(facts),
            _ => None,
        }
    }

    pub const fn ready_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::Ready(facts) => Some(facts),
            _ => None,
        }
    }

    #[must_use]
    pub const fn refusal(&self) -> Option<SettingsProblem> {
        match self {
            Self::Refused(problem) => Some(*problem),
            _ => None,
        }
    }

    // Why: a read on its way keeps the facts already shown.
    pub(super) fn reading(&mut self) {
        if !matches!(self, Self::Ready(_)) {
            *self = Self::Reading;
        }
    }
}

/// What is shown over the page: a picker or a question.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sheet {
    Instances,
    AddInstance,
    SignOut,
}

/// Everything Settings holds between frames.
#[derive(Debug, Clone, Default)]
pub struct SettingsState {
    pub locale: Locale,
    pub device: Device,
    pub open: Option<SettingsSection>,
    pub account: Held<AccountFacts>,
    pub instances: Vec<InstanceRow>,
    pub models: Held<ModelCatalogue>,
    pub agents: Held<AgentCatalogue>,
    pub servers: Held<Vec<ServerRow>>,
    pub policy: Held<PolicyFacts>,
    pub look: Held<Look>,
    pub push: Held<PushFacts>,
    pub update: Held<UpdateFacts>,
    pub about: Held<AboutFacts>,
    pub sheet: Option<Sheet>,
    pub address: TextEdit,
    // Why: the sheet's request on its way, and why its last one failed.
    pub busy: bool,
    pub sheet_problem: Option<SettingsProblem>,
    pub switching: Option<RowRef>,
    pub copied: bool,
    pub pending: Vec<PendingChoice>,
    pub notice: Option<SettingsNotice>,
    next: u64,
}

impl SettingsState {
    #[must_use]
    pub fn on(device: Device) -> Self {
        Self {
            device,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn sections(&self) -> Vec<SettingsSection> {
        SettingsSection::ALL
            .into_iter()
            .filter(|section| self.device.offers(*section))
            .collect()
    }

    // Why: why the page's facts are not there, when the host refused them.
    #[must_use]
    pub const fn refusal(&self, section: SettingsSection) -> Option<SettingsProblem> {
        match section {
            SettingsSection::Account => self.account.refusal(),
            SettingsSection::Models => self.models.refusal(),
            SettingsSection::Agents => self.agents.refusal(),
            SettingsSection::Servers => self.servers.refusal(),
            SettingsSection::Permissions => self.policy.refusal(),
            SettingsSection::Appearance => self.look.refusal(),
            SettingsSection::Notifications => self.push.refusal(),
            SettingsSection::Updates => self.update.refusal(),
            SettingsSection::About => self.about.refusal(),
            SettingsSection::Shortcuts => None,
        }
    }

    #[must_use]
    pub fn saving(&self, change: &Change) -> bool {
        let kind = std::mem::discriminant(change);
        self.pending
            .iter()
            .any(|pending| std::mem::discriminant(&pending.undo) == kind)
    }

    #[must_use]
    pub fn problem_text(&self, problem: SettingsProblem) -> String {
        problem.text(self.locale, self.device)
    }

    pub(super) const fn ticket(&mut self) -> ChoiceTicket {
        self.next += 1;
        ChoiceTicket(self.next)
    }

    pub(super) fn reading(&mut self, section: SettingsSection) {
        match section {
            SettingsSection::Account => self.account.reading(),
            SettingsSection::Models => self.models.reading(),
            SettingsSection::Agents => self.agents.reading(),
            SettingsSection::Servers => self.servers.reading(),
            SettingsSection::Permissions => self.policy.reading(),
            SettingsSection::Appearance => self.look.reading(),
            SettingsSection::Notifications => self.push.reading(),
            SettingsSection::Updates => self.update.reading(),
            SettingsSection::About => self.about.reading(),
            SettingsSection::Shortcuts => {},
        }
    }

    pub(super) fn refuse(&mut self, section: SettingsSection, problem: SettingsProblem) {
        match section {
            SettingsSection::Account => self.account = Held::Refused(problem),
            SettingsSection::Models => self.models = Held::Refused(problem),
            SettingsSection::Agents => self.agents = Held::Refused(problem),
            SettingsSection::Servers => self.servers = Held::Refused(problem),
            SettingsSection::Permissions => self.policy = Held::Refused(problem),
            SettingsSection::Appearance => self.look = Held::Refused(problem),
            SettingsSection::Notifications => self.push = Held::Refused(problem),
            SettingsSection::Updates => self.update = Held::Refused(problem),
            SettingsSection::About => self.about = Held::Refused(problem),
            SettingsSection::Shortcuts => {},
        }
    }
}
