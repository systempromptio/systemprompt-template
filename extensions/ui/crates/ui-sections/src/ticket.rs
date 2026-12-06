//! What a section hands the host with a change: the ticket its answer or
//! refusal comes back with, and the change drawn before the host keeps it.

use crate::row::RowRef;

/// One change on its way to the host, so its answer finds what it changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ticket(pub(crate) u64);

impl Ticket {
    // Why: a host names a ticket in a row key or a press it hands back.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.0
    }
}

/// One change sent to the host, drawn until its next read shows it; `P`
/// is what the section draws in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Optimism<P> {
    pub ticket: Ticket,
    pub id: RowRef,
    pub pending: P,
    // Why: kept by the host; drawn until its next read shows it.
    pub settled: bool,
}
