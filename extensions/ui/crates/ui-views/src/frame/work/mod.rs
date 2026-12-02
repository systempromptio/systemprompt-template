//! The working pane: the right-hand column that holds the subject in hand (a
//! Drive document,
//!
//! an artifact, a diff, a brain fact, a governance decision, a notice, or a
//! destination's list) beside the conversation, which binds to it.
//!
//! [`model`] is the pane's history and binding as plain data, [`fit`] the
//! rule that shares the window's width between the sidebar, the
//! conversation and the pane, [`pane`] the pane's chrome around a body the
//! caller draws, and [`subject_chip`] the line above the composer that
//! names the bound subject. [`columns`] lays the three out side by side at
//! Regular and Wide, with dividers that resize the sides, [`pushed`] shows
//! the pane as a page over the conversation at Compact, and [`toggles`]
//! draws the title bar's side toggles and maps their chords. A press never
//! changes state here: it hands the host a [`WorkIntent`] through the
//! [`WorkDispatch`] function it passes in.

mod columns;
mod commands;
mod fit;
mod model;
mod overlay;
mod pane;
mod pushed;
pub(crate) mod strings;
mod subject_chip;
pub mod tabs;
mod toggles;

pub use columns::{
    BIG_STEP, ColumnAccess, ColumnDrag, ColumnEvents, Columns, PANE_DEFAULT, STEP, columns,
    sidebar_default,
};
pub use commands::{palette_intent, work_commands, work_palette_entries, work_palette_entries_in};
pub use fit::{
    CHAT_MIN, Fit, HAIRLINE, PANE_MAX, PANE_MIN, SIDEBAR_MAX, SIDEBAR_MIN, Shown, SideWant, fit,
    pane_max,
};
pub use model::{DestinationView, Place, SectionFocus, SectionMode, WorkPane, WorkSubject};
pub use pane::{
    PANE_DESTINATIONS, ask_control, back_control, close_control, close_control_in, forward_control,
    work_pane, work_pane_offering,
};
pub(super) use pushed::pushed;
pub use subject_chip::{subject_chip, subject_icon};
pub use toggles::{
    PANE_CHORD, SIDEBAR_CHORD, chord, chord_for, pane_toggle, pane_toggle_in, sidebar_toggle,
    sidebar_toggle_in,
};

/// What a press in the working pane, its chip or a proposal asks the host
/// to do. A width is in points, as the drag on a side's edge left it.
#[derive(Debug, Clone, PartialEq)]
pub enum WorkIntent {
    TogglePane,
    ToggleSidebar,
    ResizeSidebar(f32),
    ResizePane(f32),
    Open(WorkSubject),
    Back,
    Forward,
    Close,
    ClearBinding,
    AskAbout,
    // Why: a proposal in conflict is reviewed again against the document as
    // it now stands, so its Reload asks the host to read the document anew.
    ReloadProposals { document: String },
}

/// One of the two sides the conversation sits between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Sidebar,
    Pane,
}

/// How a working pane view hands an intent to the host's state.
pub type WorkDispatch<S> = fn(&mut S, WorkIntent);
