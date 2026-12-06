//! Scheduled as a destination: the routines this device and the account
//! keep, drawn in the centre as their own page.
//!
//! The section itself (its state, intents and reducer) is
//! `systemprompt_ui_sections::scheduled`, and the views draw it. This module
//! is the desktop's adapter: the routines extension's local store read as the
//! section's rows (`rows`, `convert`), each request of the section's port
//! carried out through that store and the farm (`port`, `effect`), and what
//! they answer handed back (`events`). An edit made offline waits in the
//! store's outbox for the next sync pass.

pub mod cloud_chat;
mod convert;
mod credentials;
pub mod desks;
mod desks_cloud;
mod desks_draw;
mod draw;
mod effect;
mod events;
mod form_options;
mod forms;
mod intents;
pub mod plans;
mod port;
mod rows;
pub mod runs;
mod words;

use systemprompt_routines::store::{DeviceOwner, StoredRoutine, StoredRoutines};
use systemprompt_ui_sections::scheduled::Ticket;
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::KeyEvent;
use systemprompt_ui_views::frame::{Destination, page_key as table_key};
use systemprompt_ui_views::plans::{plan_dock_bindings_in, plans_panel_bindings_in};
use systemprompt_ui_views::scheduled::credentials::{
    credentials_bindings_in, credentials_dispatch,
};
use systemprompt_ui_views::scheduled::detail::scheduled_detail_bindings;
use systemprompt_ui_views::scheduled::form::{dispatch, routine_form_bindings_in};
use systemprompt_ui_views::scheduled::list::scheduled_list_bindings;
use systemprompt_ui_views::scheduled::proposals::routine_proposal_bindings_in;
use systemprompt_ui_views::scheduled::runs::{run_view_bindings_in, runs_panel_bindings_in};
use systemprompt_ui_views::scheduled::strings::{ScheduledWords, word};
use systemprompt_ui_views::transcript::RowRef;

use super::{LiveApp, Page};

pub use draw::page;
pub use effect::{ScheduledEffect, ScheduledEvent, run, run_on};
pub use events::on_event;
pub(crate) use forms::follow as follow_form;
pub use intents::{intent, open};
pub use systemprompt_ui_sections::scheduled::{ScheduledPage, ScheduledProblem, ScheduledState};
pub use words::ScheduledHostWords;

pub const ID: &str = "scheduled";

/// What this device holds beside the section: the last read of the routines
/// store the section's rows are made from, and this device as an owner.
#[derive(Debug, Clone, Default)]
pub struct ScheduledSource {
    pub store: Option<StoredRoutines>,
    // Why: this device as an owner, for Move to this computer.
    pub here: Option<DeviceOwner>,
    // Why: the time the next runs are counted from, in milliseconds; moved
    // on by each read and each tick.
    pub now: i64,
    // Why: the routine the form's save in flight makes or changes.
    pub saving: Option<(Ticket, RowRef)>,
}

impl ScheduledSource {
    #[must_use]
    pub fn stored(&self, id: &RowRef) -> Option<&StoredRoutine> {
        self.store
            .as_ref()?
            .routines
            .iter()
            .find(|stored| stored.id.as_str() == id.0)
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
    let unread = app.scheduled.shown().iter().filter(|r| r.unread).count();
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
        ScheduledPage::Run if cloud_chat::is_open(app) => cloud_chat::page_key(app, ev),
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
