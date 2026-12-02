//! Which routines the list shows and in what order: the tab, the state and
//! owner filters, the search and the sort, applied in that order.

use std::cmp::Ordering;

use systemprompt_ui_components::multiselect::Pick;

use super::status::{RoutineStatus, routine_status};
use crate::scheduled::model::{
    ListOrder, RoutinePlace, RoutineRow, RoutineSort, RoutineState, ScheduledList, ScheduledTab,
    StatusFilter,
};

#[must_use]
pub fn in_tab(tab: ScheduledTab, row: &RoutineRow) -> bool {
    match tab {
        ScheduledTab::Mine => row.mine,
        ScheduledTab::Shared => row.shared && !row.mine,
        ScheduledTab::Cloud => row.place == RoutinePlace::Cloud,
        ScheduledTab::Paused => row.state == RoutineState::Paused,
    }
}

fn matches_state(filter: &str, row: &RoutineRow) -> bool {
    let status = routine_status(row);
    StatusFilter::ALL
        .into_iter()
        .find(|f| f.value() == filter)
        .is_some_and(|f| match f {
            StatusFilter::Active => row.state == RoutineState::Active,
            StatusFilter::Paused => row.state == RoutineState::Paused,
            StatusFilter::Failing => status == RoutineStatus::Failing,
            StatusFilter::Running => row.last.is_some_and(|l| l.state.is_live()),
        })
}

fn picked(pick: &Pick, test: impl Fn(&str) -> bool) -> bool {
    match pick {
        Pick::All => true,
        Pick::Some(values) => values.iter().any(|v| test(v)),
    }
}

fn compare(order: ListOrder, a: &RoutineRow, b: &RoutineRow) -> Ordering {
    let by_name = || a.name.to_lowercase().cmp(&b.name.to_lowercase());
    // Why: a routine with no next or last run sorts after every one that has.
    let ordered = match order.by {
        RoutineSort::Name => by_name(),
        RoutineSort::NextRun => match (a.next, b.next) {
            (Some(x), Some(y)) if x.sooner(y) => Ordering::Less,
            (Some(x), Some(y)) if y.sooner(x) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            _ => by_name(),
        },
        RoutineSort::LastRun => match (a.last, b.last) {
            (Some(x), Some(y)) => elapsed_rank(x.ago)
                .cmp(&elapsed_rank(y.ago))
                .then_with(by_name),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => by_name(),
        },
    };
    if order.descending {
        ordered.reverse()
    } else {
        ordered
    }
}

const fn elapsed_rank(e: systemprompt_ui_components::locale::Elapsed) -> u64 {
    use systemprompt_ui_components::locale::Elapsed;
    match e {
        Elapsed::Now => 0,
        Elapsed::Minutes(n) => n,
        Elapsed::Hours(n) => n * 60,
        Elapsed::Days(n) => n * 1440,
        Elapsed::Weeks(n) => n * 10080,
    }
}

#[must_use]
pub fn visible(model: &ScheduledList) -> Vec<&RoutineRow> {
    let needle = model.search.trim().to_lowercase();
    let mut rows: Vec<&RoutineRow> = model
        .rows
        .iter()
        .filter(|r| in_tab(model.tab, r))
        .filter(|r| picked(&model.states, |v| matches_state(v, r)))
        .filter(|r| picked(&model.owners, |v| v == r.owner))
        .filter(|r| needle.is_empty() || r.name.to_lowercase().contains(&needle))
        .collect();
    rows.sort_by(|a, b| compare(model.order, a, b));
    rows
}

#[must_use]
pub fn owners(model: &ScheduledList) -> Vec<String> {
    let mut all: Vec<String> = model.rows.iter().map(|r| r.owner.clone()).collect();
    all.sort();
    all.dedup();
    all
}

#[must_use]
pub fn narrowed(model: &ScheduledList) -> bool {
    !model.search.trim().is_empty() || model.states != Pick::All || model.owners != Pick::All
}
