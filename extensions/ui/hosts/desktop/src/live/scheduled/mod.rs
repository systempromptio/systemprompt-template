//! Scheduled as a destination: the routines this device and the account
//! keep, drawn in the centre as their own page.
//!
//! The list (tabs, chips, filters, search, sort, row menus, bulk), the detail
//! of one routine, the form that creates or edits one and the credentials
//! pane, all read from the routines extension's local store and written
//! through it (`RoutinesHandle::edit`), so an edit made offline waits in the
//! store's outbox for the next sync pass. A change is drawn at once and put
//! back, with its failure named, when the store or the instance refuses it.

mod convert;
mod credentials;
pub mod desks;
mod desks_draw;
mod draw;
mod effect;
mod events;
mod forms;
mod intents;
pub mod plans;
mod rows;
pub mod runs;
mod words;

use chrono::Utc;
use systemprompt_routines::model::{RoutineCredential, RoutineId};
use systemprompt_routines::store::{DeviceOwner, StoredRoutine, StoredRoutines};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::components::theme::rune::{KeyEvent, TextEdit};
use systemprompt_ui_views::frame::{Destination, page_key as table_key};
use systemprompt_ui_views::plans::{plan_dock_bindings_in, plans_panel_bindings_in};
use systemprompt_ui_views::scheduled::credentials::{
    CredentialsPane, credentials_bindings_in, credentials_dispatch,
};
use systemprompt_ui_views::scheduled::detail::scheduled_detail_bindings;
use systemprompt_ui_views::scheduled::form::{
    CloudFarm, RoutineForm, dispatch, routine_form_bindings_in,
};
use systemprompt_ui_views::scheduled::list::scheduled_list_bindings;
use systemprompt_ui_views::scheduled::model::{
    DeleteAsk, ListOrder, ScheduledList, ScheduledLoad, ScheduledTab,
};
use systemprompt_ui_views::scheduled::proposals::routine_proposal_bindings_in;
use systemprompt_ui_views::scheduled::runs::{run_view_bindings_in, runs_panel_bindings_in};
use systemprompt_ui_views::scheduled::strings::{ScheduledWords, word};
use systemprompt_ui_views::transcript::RowRef;

use super::{LiveApp, Page};

pub use draw::page;
pub use effect::{ScheduledEffect, ScheduledEvent, ScheduledProblem, run, run_on};
pub use events::on_event;
pub(crate) use forms::follow as follow_form;
pub use intents::{intent, open};
pub use words::ScheduledHostWords;

pub const ID: &str = "scheduled";

/// Which of Scheduled's pages the centre shows.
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

/// A change drawn before the store has taken it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduledPending {
    Enabled(bool),
    Removed,
}

/// One change sent to the store, kept until the store's next read shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledOptimism {
    pub ticket: u64,
    pub id: RoutineId,
    pub pending: ScheduledPending,
    pub settled: bool,
}

/// Scheduled as this window holds it: the last read of the store, the
/// list's filters, the page shown, the open form and the credentials pane.
#[derive(Debug, Clone)]
pub struct ScheduledState {
    pub locale: Locale,
    pub store: Option<StoredRoutines>,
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
    pub editing: Option<RoutineId>,
    pub saving: Option<(u64, RoutineId)>,
    pub credentials: CredentialsPane,
    pub held: Vec<RoutineCredential>,
    pub cloud: CloudFarm,
    pub optimism: Vec<ScheduledOptimism>,
    pub launching: Option<RoutineId>,
    // Why: this device as an owner, for Move to this computer.
    pub here: Option<DeviceOwner>,
    // Why: the time the next runs are counted from, in milliseconds; moved
    // on by each read and each tick.
    pub now: i64,
    pub watching: bool,
    pub tickets: u64,
}

impl Default for ScheduledState {
    fn default() -> Self {
        Self {
            locale: Locale::En,
            store: None,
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
            held: Vec::new(),
            cloud: CloudFarm::default(),
            optimism: Vec::new(),
            launching: None,
            here: None,
            now: Utc::now().timestamp_millis(),
            watching: false,
            tickets: 0,
        }
    }
}

impl ScheduledState {
    #[must_use]
    pub fn pending_of(&self, id: &RoutineId) -> Option<&ScheduledPending> {
        self.optimism
            .iter()
            .rev()
            .find(|o| &o.id == id)
            .map(|o| &o.pending)
    }

    #[must_use]
    pub fn stored(&self, id: &RowRef) -> Option<&StoredRoutine> {
        self.store
            .as_ref()?
            .routines
            .iter()
            .find(|stored| stored.id.as_str() == id.0)
    }

    pub const fn ticket(&mut self) -> u64 {
        self.tickets += 1;
        self.tickets
    }

    #[must_use]
    pub fn load(&self) -> ScheduledLoad {
        if self.offline {
            return ScheduledLoad::Offline;
        }
        match (&self.store, self.failed) {
            (Some(_), _) => ScheduledLoad::Ready,
            (None, None) => ScheduledLoad::Loading,
            (None, Some(problem)) => ScheduledLoad::Failed {
                cause: problem.words().text(self.locale).to_owned(),
            },
        }
    }

    #[must_use]
    pub fn list(&self) -> ScheduledList {
        ScheduledList {
            locale: self.locale,
            load: self.load(),
            tab: self.tab,
            rows: self.rows(),
            search: self.query.clone(),
            states: self.states.clone(),
            owners: self.owners.clone(),
            order: self.order,
            selected: self.selected.clone(),
            menu: self.menu.clone(),
            confirm: self.confirm.clone(),
        }
    }
}

#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    matches!(&app.page, Page::Destination(id) if id == ID)
}

// Why: Scheduled in the sidebar for a signed-in person, with the runs not
// yet looked at as its count; the routines extension is always linked.
#[must_use]
pub fn entry(app: &LiveApp) -> Option<Destination> {
    if app.needs_sign_in() {
        return None;
    }
    let unread = app.scheduled.rows().iter().filter(|r| r.unread).count();
    Some(Destination {
        id: ID.to_owned(),
        label: word(app.locale, ScheduledWords::Title).to_owned(),
        icon: &kit_glyphs::REFRESH,
        count: (unread > 0).then(|| u64::try_from(unread).unwrap_or(u64::MAX)),
        selected: is_open(app),
        unavailable: None,
    })
}

// Why: the shown page's own keys, from the tables the palette lists.
pub fn page_key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    let locale = app.locale;
    match app.scheduled.page {
        ScheduledPage::List => {
            table_key(
                app,
                ev,
                &routine_proposal_bindings_in(locale),
                desks::proposal,
            ) || table_key(app, ev, &scheduled_list_bindings(locale), intent)
        },
        ScheduledPage::Detail(_) => table_key(app, ev, &scheduled_detail_bindings(locale), intent),
        ScheduledPage::Form => table_key(
            app,
            ev,
            &routine_form_bindings_in(locale),
            dispatch::<LiveApp>,
        ),
        ScheduledPage::Credentials => table_key(
            app,
            ev,
            &credentials_bindings_in(locale),
            credentials_dispatch::<LiveApp>,
        ),
        ScheduledPage::Runs => {
            table_key(app, ev, &runs_panel_bindings_in(locale), desks::runs_panel)
        },
        ScheduledPage::Run => table_key(app, ev, &run_view_bindings_in(locale), desks::run_view),
        ScheduledPage::Plans => {
            table_key(app, ev, &plan_dock_bindings_in(locale), desks::plan_dock)
                || table_key(
                    app,
                    ev,
                    &plans_panel_bindings_in(locale),
                    desks::plans_panel,
                )
        },
    }
}
