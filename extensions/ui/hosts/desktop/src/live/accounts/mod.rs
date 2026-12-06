//! The instances this device knows, joined to the window: the Instances
//! page, the instance pill, the lapse banner and the session expiry dialog.
//!
//! Core's account store holds the instances, their credentials and the active
//! one; core's instance ledger (`systemprompt_harness::client::instances`)
//! holds the person's order, names and lapses beside it. The window keeps a
//! copy of the ledger, changes it with the ledger's own calls and hands every
//! change to the services to save (`InstancesEffect::Save`).

mod add;
mod choose;
mod draw;
mod effect;
mod events;
mod intents;
mod launch_floor;
mod model;
mod people;
mod run;

use systemprompt_harness::client::instances::{InstanceLedger, InstanceObservations};
use systemprompt_harness::sync::AccountCounts;
use systemprompt_identifiers::AccountId;
use systemprompt_ui_views::accounts::{
    AccountsIntent, AddProbe, InstancesEdits, InstancesHost, RenameProblem, SignInOutcome as Ended,
};
use systemprompt_ui_views::transcript::RowRef;

use super::{LiveApp, Page};

pub use choose::{choose_instance, choose_stage, finalized, finish, proceed, retry_choose};
pub use draw::{banner, expiry_layer, page, page_key, pill};
pub use effect::{InstancesEffect, InstancesEvent};
pub use events::{follow_accounts, on_event, sync_heard};
pub use intents::intent;
pub use model::{expiry_model, lapse_model, page_model, pill_model};
pub use people::{acting, clock};
pub use run::run;
pub use run::{resumed, woke};

pub const ID: &str = "instances";

/// What the window holds of its instances between frames.
///
/// The ledger as last read and changed, what probes and the session have
/// shown, the page's own state (the add dialog, the row whose name is
/// edited, its menu and removal), the pill's menu, the lapse banner
/// dismissed and the expiry shown, the sign-in again in flight with how
/// the last one ended, what the sync applied per instance and the instance
/// whose floor was read.
#[derive(Debug, Clone, Default)]
pub struct InstancesDesk {
    pub ledger: InstanceLedger,
    pub loaded: bool,
    pub requested: bool,
    pub seen: InstanceObservations,
    pub edits: InstancesEdits,
    pub adding: Option<AddProbe>,
    pub probing: Option<String>,
    pub renaming: Option<RowRef>,
    pub rename_problem: Option<RenameProblem>,
    pub menu: Option<RowRef>,
    pub removing: Option<RowRef>,
    pub busy: Option<RowRef>,
    pub failed: Option<String>,
    pub focus: Option<RowRef>,
    pub pill_open: bool,
    pub dismissed: Option<AccountId>,
    pub warned: Option<chrono::DateTime<chrono::Utc>>,
    pub renewing: bool,
    pub reconnecting: Option<AccountId>,
    pub outcome: Option<Ended>,
    pub last_active: Option<AccountId>,
    pub counts: AccountCounts,
    pub floor_read: Option<AccountId>,
}

#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    matches!(&app.page, Page::Destination(id) if id == ID)
}

pub fn open(app: &mut LiveApp) {
    app.instances.pill_open = false;
    app.page = Page::Destination(ID.to_owned());
}

pub(super) fn row_id(id: &AccountId) -> RowRef {
    RowRef(id.as_str().to_owned())
}

pub(super) fn account_of(app: &LiveApp, row: &RowRef) -> Option<AccountId> {
    app.accounts
        .accounts
        .iter()
        .find(|a| a.id.as_str() == row.as_str())
        .map(|a| a.id.clone())
}

impl LiveApp {
    // Why: every ledger change goes through here, so the services save the
    // ledger the window shows.
    pub(super) fn edit_ledger<T>(&mut self, change: impl FnOnce(&mut InstanceLedger) -> T) -> T {
        let before = self.instances.ledger.clone();
        let answer = change(&mut self.instances.ledger);
        if self.instances.ledger != before {
            self.push(super::Effect::Instances(InstancesEffect::Save(
                self.instances.ledger.clone(),
            )));
        }
        answer
    }
}

impl InstancesHost for LiveApp {
    fn instances_edits(&mut self) -> &mut InstancesEdits {
        &mut self.instances.edits
    }

    fn instances_send(&mut self, intent: AccountsIntent) {
        self::intent(self, intent);
        super::runner::settle(self);
    }

    fn instances_reorder(&mut self, from: usize, to: usize) {
        intents::reorder(self, from, to);
        super::runner::settle(self);
    }
}
