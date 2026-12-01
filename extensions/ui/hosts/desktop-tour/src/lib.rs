//! The desktop host's fixtures and tours, kept out of the shipped `harness`
//! binary: the frame state drawn from fixtures, every registered screen
//! state and the runner that checks them, and the live window's tour over a
//! signed-in data root. A library, so the motion audit drives the same
//! states the tour checks.

pub mod frame_app;
pub mod live;
pub mod tour;
