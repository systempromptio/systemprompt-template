//! The pickers: scoped command palettes for a model, a mode, an agent, a
//! project, a session, a file to mention and a slash command. Each is the
//! command palette's overlay (a centred panel on the overlay elevation over a
//! frosted scrim, ranked by the kit's subsequence ranking with the matched
//! characters emphasised, grouped, the most recent first while the query is
//! empty) with the states a list needs: skeleton rows in the final geometry
//! while loading, an empty list and an empty search each with a next step,
//! an error, offline and a policy refusal each with their cause, and at Wide
//! a detail column for the active row. Choosing a model or a mode flies its
//! label to the composer's chip.
//!
//! The host owns a [`PickerState`] and the list it shows; a choice hands
//! it a [`PickerIntent`].

mod bindings;
mod body;
mod items;
mod keys;
mod rank;
mod row;
mod state;
mod strings;
mod view;

pub use bindings::picker_bindings;
pub use items::{
    Fact, PickerItem, PickerList, agent_items, command_items, file_items, model_items,
    project_items, session_items,
};
pub(crate) use keys::{key_hints, keycaps};
pub use rank::{Ranked, ranked};
pub use row::chip_match;
pub use state::PickerState;
pub use view::{PICKER_KEY, PickerParts, picker};

use crate::transcript::RowRef;

/// Which list a picker offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PickerKind {
    Model,
    Mode,
    Agent,
    Project,
    Session,
    File,
    Command,
}

/// What a picker asks the host to do. `Choose` names the chosen item by
/// its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerIntent {
    Open(PickerKind),
    Choose(RowRef),
    Close,
    Retry,
}

/// How a picker hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, PickerIntent);

/// The host's lens onto its picker state and its intent handler.
pub struct PickerHost<S> {
    pub state: fn(&mut S) -> &mut PickerState,
    pub send: Dispatch<S>,
}

impl<S> Clone for PickerHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for PickerHost<S> {}
