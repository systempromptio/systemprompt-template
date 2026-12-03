//! The approvals page: the requests waiting on the person, most urgent first,
//! then the decisions taken recently, each row opening its request.
//!
//! Loading is skeleton rows at the row's own height; nothing waiting and
//! nothing decided is one muted line; a first read that failed or a refusal
//! each say why with one way forward; a list kept after a failed refresh
//! is drawn under one quiet line saying when and why.
//!
//! Views are pure: the section (`systemprompt_ui_sections::approvals`) holds
//! the state and moves it, and its models and intent are re-exported here.
//! [`approvals_page`] draws the queue or the request the section holds open;
//! [`queue_cards`], [`request_cards`] and [`widening_cards`] are the grouped
//! Compact content for a host whose chrome owns the title and the scroll. A
//! call held inside a conversation is answered in the composer's place
//! (`crate::docks::slot_view`).

mod answers;
mod bindings;
mod cards;
#[cfg(test)]
mod locale_tests;
mod page;
mod request;
mod row;
mod strings;
mod view;

use systemprompt_ui_components::theme::rune::TextEdit;

pub use bindings::approvals_bindings_in;
pub use cards::{QUEUE_CARDS_KEY, queue_cards};
pub use page::approvals_page;
pub use answers::widening_cards;
pub use request::{Confirming, REQUEST_KEY, request_cards};
pub use systemprompt_ui_sections::approvals::ApprovalsIntent;
pub use systemprompt_ui_sections::approvals::model::{
    ApprovalsModel, Decision, Lasting, QueueLoad, RecentApproval, RecentOutcome, RequestFace,
    RequestModel, WaitingApproval, WaitingRequest, Widening,
};
pub use view::{APPROVALS_HEADING, APPROVALS_KEY, approvals};

// Why: the title of the widening confirmation, for a host that shows
// [`widening_cards`] its own way.
#[must_use]
pub fn confirm_title(locale: systemprompt_ui_components::locale::Locale) -> &'static str {
    strings::word(locale, strings::ApprovalWords::ConfirmAllow)
}

/// How the approvals page hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, ApprovalsIntent);

/// The host's lens onto the reason typed with a denial and its intent
/// handler.
#[derive(Debug)]
pub struct ApprovalsHost<S> {
    pub reason: fn(&mut S) -> &mut TextEdit,
    pub send: Dispatch<S>,
}

impl<S> Clone for ApprovalsHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ApprovalsHost<S> {}
