//! Scheduled as one window or one phone holds it: the routines last read,
//! the list's filters, the page shown, the open form, the credentials pane
//! and every change drawn before the host has kept it.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::multiselect::Pick;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::credentials::CredentialsPane;
use super::form::{CloudFarm, RoutineForm};
use super::model::{
    ChangeEntry, DeleteAsk, ListOrder, PageChrome, RoutineRow, RoutineState, RunSummary,
    ScheduledDetail, ScheduledList, ScheduledLoad, ScheduledTab,
};
use super::problem::{ScheduledNotice, ScheduledProblem};
use crate::row::RowRef;

/// One change on its way to the host, so its answer finds what it changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ticket(u64);

/// Which of Scheduled's pages is shown.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ScheduledPage {
    #[default]
    List,
    Detail(RowRef),
    Form,
    Credentials,
    Runs,
    Run,
    Plans,
}

/// A change drawn before the host has kept it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pending {
    Enabled(bool),
    Removed,
}

/// One change sent to the host, kept until its next read shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Optimism {
    pub ticket: Ticket,
    pub id: RowRef,
    pub pending: Pending,
    pub settled: bool,
}

/// What the host read of one routine beyond its row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RoutineFacts {
    pub id: RowRef,
    pub prompt: String,
    pub agent: String,
    pub model: String,
    pub credentials: Vec<String>,
    pub runs: Vec<RunSummary>,
    pub history: Vec<ChangeEntry>,
}

/// The Scheduled section.
#[derive(Debug, Clone)]
pub struct ScheduledState {
    pub locale: Locale,
    pub chrome: PageChrome,
    // Why: `None` until the host's first read answers.
    pub rows: Option<Vec<RoutineRow>>,
    pub facts: Option<RoutineFacts>,
    pub failed: Option<ScheduledProblem>,
    pub offline: bool,
    pub tab: ScheduledTab,
    pub search: TextEdit,
    pub query: String,
    pub states: Pick,
    pub owners: Pick,
    pub order: ListOrder,
    pub selected: Vec<RowRef>,
    pub menu: Option<RowRef>,
    pub confirm: Option<DeleteAsk>,
    pub page: ScheduledPage,
    pub form: Option<RoutineForm>,
    // Why: the routine the form edits, `None` while it creates one.
    pub editing: Option<RowRef>,
    pub saving: Option<Ticket>,
    pub credentials: CredentialsPane,
    pub cloud: CloudFarm,
    pub optimism: Vec<Optimism>,
    pub launching: Option<RowRef>,
    pub notice: Option<ScheduledNotice>,
    pub watching: bool,
    pub tickets: u64,
}

impl Default for ScheduledState {
    fn default() -> Self {
        Self {
            locale: Locale::default(),
            chrome: PageChrome::default(),
            rows: None,
            facts: None,
            failed: None,
            offline: false,
            tab: ScheduledTab::default(),
            search: TextEdit::default(),
            query: String::new(),
            states: Pick::All,
            owners: Pick::All,
            order: ListOrder::default(),
            selected: Vec::new(),
            menu: None,
            confirm: None,
            page: ScheduledPage::default(),
            form: None,
            editing: None,
            saving: None,
            credentials: CredentialsPane::default(),
            cloud: CloudFarm::default(),
            optimism: Vec::new(),
            launching: None,
            notice: None,
            watching: false,
            tickets: 0,
        }
    }
}

impl ScheduledState {
    pub const fn ticket(&mut self) -> Ticket {
        self.tickets += 1;
        Ticket(self.tickets)
    }

    #[must_use]
    pub fn pending_of(&self, id: &RowRef) -> Option<Pending> {
        self.optimism
            .iter()
            .rev()
            .find(|o| &o.id == id)
            .map(|o| o.pending)
    }

    // Why: a row as it will be once the host keeps the change in flight. A
    // routine the host cannot run or has finished stays as it reads.
    fn drawn(&self, row: &RoutineRow) -> RoutineRow {
        let mut row = row.clone();
        if let Some(Pending::Enabled(on)) = self.pending_of(&row.id)
            && matches!(row.state, RoutineState::Active | RoutineState::Paused)
        {
            row.state = if on {
                RoutineState::Active
            } else {
                row.next = None;
                RoutineState::Paused
            };
        }
        row
    }

    // Why: the routines read, less those a delete has taken off the page
    // while it goes out.
    #[must_use]
    pub fn shown(&self) -> Vec<RoutineRow> {
        self.rows
            .iter()
            .flatten()
            .filter(|row| self.pending_of(&row.id) != Some(Pending::Removed))
            .map(|row| self.drawn(row))
            .collect()
    }

    #[must_use]
    pub fn row(&self, id: &RowRef) -> Option<&RoutineRow> {
        self.rows.as_ref()?.iter().find(|row| &row.id == id)
    }

    #[must_use]
    pub fn load(&self) -> ScheduledLoad {
        if self.offline {
            return ScheduledLoad::Offline;
        }
        match (&self.rows, self.failed) {
            (Some(_), _) => ScheduledLoad::Ready,
            (None, None) => ScheduledLoad::Loading,
            (None, Some(problem @ ScheduledProblem::Withheld { .. })) => ScheduledLoad::Refused {
                reason: problem.text(self.locale),
            },
            (None, Some(problem)) => ScheduledLoad::Failed {
                cause: problem.text(self.locale),
            },
        }
    }

    #[must_use]
    pub fn list(&self) -> ScheduledList {
        ScheduledList {
            locale: self.locale,
            chrome: self.chrome,
            load: self.load(),
            tab: self.tab,
            rows: self.shown(),
            search: self.query.clone(),
            states: self.states.clone(),
            owners: self.owners.clone(),
            order: self.order,
            selected: self.selected.clone(),
            menu: self.menu.clone(),
            confirm: self.confirm.clone(),
        }
    }

    // Why: the detail of one routine: its row as drawn and what the host
    // read beyond it, empty until that read answers.
    #[must_use]
    pub fn detail_of(&self, id: &RowRef) -> Option<ScheduledDetail> {
        let routine = self.drawn(self.row(id)?);
        let facts = self
            .facts
            .as_ref()
            .filter(|facts| &facts.id == id)
            .cloned()
            .unwrap_or_default();
        Some(ScheduledDetail {
            locale: self.locale,
            chrome: self.chrome,
            load: self.load(),
            routine,
            prompt: facts.prompt,
            agent: facts.agent,
            model: facts.model,
            credentials: facts.credentials,
            runs: facts.runs,
            history: facts.history,
            confirm: self.confirm.is_some(),
            busy: self.launching.as_ref() == Some(id),
        })
    }

    // Why: the shown page's detail, when the page is one.
    #[must_use]
    pub fn detail(&self) -> Option<ScheduledDetail> {
        match &self.page {
            ScheduledPage::Detail(id) => self.detail_of(id),
            _ => None,
        }
    }
}
