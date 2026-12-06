//! Scheduled: the routines an agent runs by itself, as Dynwork draws them.
//!
//! The [`list`] of every task in tabs (mine, shared, cloud, paused) with
//! status chips, filters by state and owner, search, sort, the next and last
//! run, row menus and bulk selection; the [`detail`] of one task with its
//! schedule in words, prompt, agent, model, credentials, recent runs, enable
//! switch and the history of its changes. Views are pure: the section
//! (`systemprompt_ui_sections::scheduled`) holds the state and moves it, and
//! [`model`], the form's and the pane's types are re-exported from it here.

pub mod cloud_chat;
pub mod credentials;
pub mod detail;
pub mod form;
pub mod list;
mod page;
pub mod proposals;
pub mod runs;
pub mod strings;

use systemprompt_ui_components::theme::rune::TextEdit;

pub use page::{
    SCHEDULED_CREDENTIALS_PAGE_KEY, SCHEDULED_NOTICE_KEY, scheduled_page, scheduled_root,
};
pub use systemprompt_ui_sections::scheduled::{ScheduledIntent, model};

/// How a Scheduled view hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, ScheduledIntent);

/// The host's lens onto the list's search field and its intent handler.
#[derive(Debug)]
pub struct ScheduledHost<S> {
    pub search: fn(&mut S) -> &mut TextEdit,
    pub send: Dispatch<S>,
}

impl<S> Clone for ScheduledHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ScheduledHost<S> {}
