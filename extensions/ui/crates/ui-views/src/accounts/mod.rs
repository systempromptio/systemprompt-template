//! The instances this device is signed in to, as the desktop app draws them.
//!
//! The Instances page lists each instance with how it stands (signed in, a
//! lapsed session, the person's session expired, unreachable, a version too
//! old), adds one by its address with live validation and a probe, renames
//! one in its row, reorders them with the kit's drag list, removes one after
//! a confirm and makes one active. The instance pill names the active one
//! with a status dot and opens a menu to switch or open the page. The lapse
//! banner and the session expiry dialog say what the person sees when a
//! sign-in lapses or the person's session ends. A press never changes an
//! instance here: it hands the host an [`AccountsIntent`].

mod add;
mod bindings;
mod model;
mod notices;
mod page;
mod pill;
mod row;
mod status;
mod words;

pub use add::{UrlProblem, url_problem};
pub use bindings::accounts_bindings;
pub use model::{
    AddProbe, ExpiryNotice, InstanceRow, InstanceStatus, InstancesPage, LapseCause, LapseNotice,
    PillInstance, PillModel, RenameProblem, SignInOutcome, Synced,
};
pub use status::synced_line;
pub use notices::{EXPIRY_KEY, LAPSE_KEY, expiry_dialog, lapse_banner};
pub use page::{ADD_KEY, INSTANCES_KEY, REMOVE_KEY, instances_page};
pub use pill::{PILL_KEY, instance_pill};

use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// What a press or a key on the instances asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountsIntent {
    OpenAdd,
    CloseAdd,
    // Why: the address field changed; the host validates it and probes it.
    UrlEdited,
    Connect,
    Activate(RowRef),
    SignInAgain(RowRef),
    CancelSignIn,
    Recheck(RowRef),
    StartRename(RowRef),
    SaveRename,
    CancelRename,
    MoveUp(RowRef),
    MoveDown(RowRef),
    ToggleMenu(RowRef),
    CloseMenu,
    AskRemove(RowRef),
    ConfirmRemove,
    CancelRemove,
    Retry,
    AskForAccess,
    TogglePill,
    ClosePill,
    OpenInstances,
    DismissNotice,
    RenewSession,
    DismissExpiry,
}

/// How the pill and the notices hand an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, AccountsIntent);

/// What the host keeps for the page's kit parts: the address being added,
/// the name being edited and the drag list's drag.
#[derive(Debug, Clone, Default)]
pub struct InstancesEdits {
    pub url: TextEdit,
    pub name: TextEdit,
    pub drag: DragState,
}

/// The host's side of the Instances page: its edits, its intents and a move
/// the drag list made (from one index to another).
pub trait InstancesHost: 'static {
    fn instances_edits(&mut self) -> &mut InstancesEdits;
    fn instances_send(&mut self, intent: AccountsIntent);
    fn instances_reorder(&mut self, from: usize, to: usize);
}

fn send<S: InstancesHost>(state: &mut S, intent: AccountsIntent) {
    state.instances_send(intent);
}
