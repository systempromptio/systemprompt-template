//! The pickers: scoped command palettes for a model, a mode, an agent, a
//! project, a session, a file to mention and a slash command.
//!
//! Each is the command palette's panel on the overlay elevation, anchored to
//! the control that opened it (the search field) at Regular and Wide and a
//! bottom sheet at Compact; the model picker is a centred Acrylic dialog over a
//! scrim at Regular and Wide, with a head, its models grouped by provider and a
//! detail card beside the active row where there is room, ranked by the kit's
//! subsequence ranking with the matched characters emphasised, grouped, the
//! most recent first while the query is empty. It has the states a list needs:
//! skeleton rows in the final geometry while loading, an empty list or an empty
//! search as one muted line, a failed or offline list as one line with a retry,
//! a policy refusal with its cause, and at Wide a detail column for the active
//! row (the model modal's is a card beside it). A file's path leads its row, so
//! two files of one name are told apart.
//!
//! The host owns a [`PickerState`] and the list it shows; a choice hands
//! it a [`PickerIntent`].

mod bindings;
mod body;
mod detail;
mod head;
mod items;
mod lists;
mod rank;
mod row;
pub(crate) mod sheet;
mod state;
mod strings;
mod view;

pub use bindings::{picker_bindings, picker_bindings_in};
pub use items::{Fact, PickerItem, PickerList};
pub use lists::{
    agent_items, agent_items_in, command_items, command_items_in, file_items, file_items_in,
    model_items, model_items_in, project_items, project_items_in, session_items, session_items_in,
};
pub use rank::{Ranked, ranked};
pub use row::{Cut, truncate_middle};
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
#[derive(Debug)]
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
