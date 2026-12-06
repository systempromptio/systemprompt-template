//! The Brain: the facts the organisation holds and the proposals awaiting
//! a decision, as every host holds them.
//!
//! [`BrainState`] is the section: the facts last read with the filter and
//! the search that narrow them, the fact opened with its timeline, the
//! proposals, and the one thing standing over the page (the filter, a
//! reason, the form of a new fact, the fields being edited, the question
//! before an erasure). A view sends a [`BrainIntent`]; [`dispatch`] moves
//! the state and hands the host a [`BrainRequest`] through its
//! [`BrainPort`]; the host carries it out its own way and gives back a
//! [`BrainAnswer`], which [`answer`] takes in. A request a host cannot serve
//! is answered `Refused` with [`BrainProblem::Withheld`], and a brain the
//! instance has not enabled with [`BrainProblem::Disabled`]; the page says
//! either as its reason.

pub mod draft;
pub mod intent;
pub mod model;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod state;
pub mod words;

pub use draft::{About, DraftProblem, EnterDraft, field_lines, parse_fields};
pub use intent::BrainIntent;
pub use model::{
    Audience, BrainTab, FactAct, FactChange, FactFilter, FactRow, FactStatus, FactsRead, FieldLine,
    Origin, ProposalKind, ProposalRow, ProposalState, Ruling, ScopeMoveLine, TimelineLine,
};
pub use port::{BrainAnswer, BrainAsked, BrainPort, BrainRequest, Done, FactRead};
pub use problem::{BrainCapability, BrainProblem};
pub use reduce::{answer, dispatch, enter};
pub use state::{BrainLoad, BrainNotice, BrainState, FactOpen, Over, Write};
pub use words::BrainSay;
