//! How the list is laid out and narrowed: the order's direction, and the
//! kinds and owners shown. A pick no longer shown is let go of.

use super::super::intent::DriveIntent;
use super::super::shown::Filters;
use super::super::state::{DriveSheet, DriveState};
use crate::row::RowRef;

pub(super) fn sort_dir(s: &mut DriveState, descending: bool) {
    s.order.descending = descending;
    s.sheet = DriveSheet::None;
}

fn keep_shown_picks(s: &mut DriveState) {
    let Some(picked) = s.selected.take() else {
        return;
    };
    let shown: Vec<RowRef> = s.shown().into_iter().map(|entry| entry.id).collect();
    s.selected = Some(picked.into_iter().filter(|id| shown.contains(id)).collect());
}

pub(super) fn filters(s: &mut DriveState, intent: DriveIntent) {
    match intent {
        DriveIntent::ToggleFilters => s.filters_open = !s.filters_open,
        DriveIntent::SetKinds(kinds) => s.filters.kinds = kinds,
        DriveIntent::SetOwners(owners) => s.filters.owners = owners,
        _ => s.filters = Filters::default(),
    }
    keep_shown_picks(s);
}
