//! Artifacts: what the agent made in a conversation, drawn inline in its
//! transcript, as every host holds them.
//!
//! [`ArtifactState`] is the section: every artifact the conversation holds,
//! by reference until its body is read, and how each one is looked at (open
//! or folded, sorted, filtered, a form's draft). A view sends an
//! [`ArtifactIntent`]; [`dispatch`] moves the state and hands the host an
//! [`ArtifactRequest`] through its [`ArtifactPort`]; the host carries it
//! out and gives back an [`ArtifactAnswer`], which [`answer`] takes in. A
//! request a host cannot serve is answered `Refused` with
//! [`ArtifactProblem::Withheld`], and the block says so.

pub mod body;
pub mod edit;
pub mod intent;
pub mod kept;
pub mod kinds;
pub mod port;
pub mod problem;
pub mod reduce;
mod reduce_edit;
mod reduce_kept;
pub mod shown;
pub mod state;
pub mod tell;
pub mod versions;
pub mod words;

pub use body::{
    ArtifactBody, ArtifactColumn, ArtifactListItem, BodyKind, Field, FieldControl, Plot, Point,
    Series, Value,
};
pub use edit::{EditFault, EditNote, EditOp, EditTarget, apply, editable, editable_now};
pub use intent::ArtifactIntent;
pub use kept::{
    ActionKind, Consent, Declared, Freshness, KeepPhase, Kept, KeptItem, KeptRef, Live, LiveAction,
    LiveRefusal, LiveSource, Stamp,
};
pub use kinds::{Block, BlockSpan, Picture, PictureSource, Polarity, Tile};
pub use port::{ArtifactAnswer, ArtifactAsked, ArtifactPort, ArtifactRequest};
pub use problem::ArtifactProblem;
pub use reduce::{answer, dispatch, enter};
pub use shown::{ShownRow, next_sort, shown_rows, table_text};
pub use state::{
    Artifact, ArtifactLook, ArtifactState, Editing, Load, SortDir, Sorting, Submit, Writing,
};
pub use tell::tell_text;
pub use versions::{Shelf, Shelved, VersionRef};
pub use words::ArtifactSay;
