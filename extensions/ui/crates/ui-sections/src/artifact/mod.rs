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
pub mod intent;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod shown;
pub mod state;
pub mod words;

pub use body::{Body, BodyKind, Column, Field, FieldControl, Item, Plot, Point, Series, Value};
pub use intent::ArtifactIntent;
pub use port::{ArtifactAnswer, ArtifactPort, ArtifactRequest, Asked};
pub use problem::ArtifactProblem;
pub use reduce::{answer, dispatch, enter};
pub use shown::{ShownRow, next_sort, shown_rows, table_text};
pub use state::{Artifact, ArtifactState, Load, Look, SortDir, Sorting, Submit};
pub use words::ArtifactSay;
