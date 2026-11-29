//! The agent and model the composer's next submission goes to: view-local
//! state, picked in the composer and read when it submits.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Selection {
    pub(crate) agent: Option<String>,
    pub(crate) model: Option<String>,
}
