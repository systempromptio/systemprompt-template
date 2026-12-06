//! Conversation: the sessions a person has had with their agents and the one
//! open now, as every host holds them.
//!
//! [`ConversationState`] is the section: the session list with its search,
//! its archived view and the rename, archive and delete in flight; the open
//! transcript with its lines, the calls it holds and whether a reply is
//! streaming; the composer's draft, agent and sheets; and the menu of one
//! message. A view sends a [`ConversationIntent`]; [`dispatch`] moves the
//! state and hands the host a [`ConversationRequest`] through its
//! [`ConversationPort`]; what the host heard comes back as a
//! [`ConversationAnswer`], which [`answer`] takes in. What a host cannot
//! serve it declares in [`Serves`] before anything is drawn, so no control
//! for it exists; a request for it is still answered `Refused` with
//! [`ConversationProblem::Withheld`].
//!
//! The calls a transcript holds are the Approvals section's own
//! [`crate::approvals::model::WaitingApproval`]; deciding one is an
//! [`crate::approvals::ApprovalsIntent`], not an intent of this section.

pub mod intent;
pub mod lines;
pub mod model;
pub mod naming;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod sessions;
pub mod state;
pub mod transcript;
pub mod words;

pub use intent::ConversationIntent;
pub use port::{
    ConversationAnswer, ConversationAsked, ConversationPort, ConversationRequest, MessageAct,
    SessionChange,
};
pub use problem::{ConversationCapability, ConversationProblem, Serves};
pub use reduce::{answer, dispatch, enter};
pub use state::{ComposerSheet, ConversationState, Feel, Follow, PassingWord, Ticket};
pub use words::ConversationSay;
