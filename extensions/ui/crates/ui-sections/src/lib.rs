//! The sections of the app as every host shares them: what a section holds,
//! what a person can ask of it, how it moves, and the one port a host serves.
//!
//! A section is four parts. Its **state** is everything a page of it reads.
//! Its **intents** are the presses and keys a view sends. Its **reducer**
//! (`dispatch` for an intent, `answer` for what the host heard back) moves
//! the state and does nothing else: no clock, no network, no drawing. Its
//! **port** is the one trait a host implements: lend the state, carry out a
//! request. The views draw a section's state; the desktop and the phone each
//! adapt its port to what they run on, and answer what they cannot serve
//! with a stated refusal.

pub mod approvals;
pub mod artifact;
pub mod brain;
pub mod chrome;
pub mod conversation;
pub mod drive;
pub mod governance;
pub mod notifications;
pub mod row;
pub mod scheduled;
pub mod settings;
pub mod ticket;
