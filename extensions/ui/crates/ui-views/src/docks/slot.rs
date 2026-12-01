//! The one question every host asks of the composer's place: is it the
//! composer, or a request held there, and which of how many. Whatever blocks
//! the conversation takes the composer's place; the two are never drawn
//! together.

use super::{DockRequest, DockState};

/// What stands in the composer's place. `at` is the held request's place
/// in the queue from 0, `of` how many wait in all.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ComposerSlot<'a> {
    Composer,
    Held {
        head: &'a DockRequest,
        at: usize,
        of: usize,
    },
}

/// Where the host moves focus after a change: the dock on an arrival, the
/// composer's input once the place is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotFocus {
    Dock,
    Composer,
}

#[must_use]
pub fn composer_slot(state: &DockState) -> ComposerSlot<'_> {
    match (state.head_at(), state.head()) {
        (Some(at), Some(head)) => ComposerSlot::Held {
            head,
            at,
            of: state.requests.len(),
        },
        _ => ComposerSlot::Composer,
    }
}
