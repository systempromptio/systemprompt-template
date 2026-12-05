//! A picker's list (models, agents, sessions, projects): its entries keyed by
//! the surface's own key, the group each falls in, and what to show when it
//! lists none.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::screens::states::{ScreenState, ScreenStates};

/// One entry. `recent` is its place among the recently used, newest 0;
/// `current` for the one in use now. `group` and `label` are instance data
/// (a provider, a model name), never the surface's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickerEntry<K> {
    pub key: K,
    pub label: String,
    pub group: Option<String>,
    pub recent: Option<usize>,
    pub current: bool,
    pub enabled: bool,
}

/// The list a picker draws.
///
/// `Loading` while read, `NoMatches` when a search hides every
/// entry, otherwise the entries in the order to draw them. `filtered` keeps
/// the entries whose label holds the query in any case, recent first and
/// the rest in their order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerList<K> {
    Loading,
    NoMatches,
    Entries(Vec<PickerEntry<K>>),
}

impl<K> PickerList<K> {
    #[must_use]
    pub fn filtered(entries: Vec<PickerEntry<K>>, query: &str) -> Self {
        let needle = query.trim().to_lowercase();
        let mut kept: Vec<PickerEntry<K>> = entries
            .into_iter()
            .filter(|entry| needle.is_empty() || entry.label.to_lowercase().contains(&needle))
            .collect();
        if kept.is_empty() && !needle.is_empty() {
            return Self::NoMatches;
        }
        kept.sort_by_key(|entry| entry.recent.unwrap_or(usize::MAX));
        Self::Entries(kept)
    }
}

impl<K> ScreenStates for PickerList<K> {
    const STATES: &'static [ScreenState] =
        &[ScreenState::Loading, ScreenState::Empty, ScreenState::Ready];

    fn screen_state(&self) -> ScreenState {
        match self {
            Self::Loading => ScreenState::Loading,
            Self::NoMatches => ScreenState::Empty,
            Self::Entries(entries) if entries.is_empty() => ScreenState::Empty,
            Self::Entries(_) => ScreenState::Ready,
        }
    }
}
