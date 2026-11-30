//! The roster's sortable column set, and the header row built from it.
//!
//! One list so the header row and the sort contract cannot drift apart: a
//! column with no arm in the repository's `ORDER BY` ladder would render a link
//! that changes nothing.

use crate::repositories::users::roster::RosterSort;

use super::RosterUrlState;
use crate::handlers::ssr::types::SortHeaderView;
use crate::handlers::ssr::types::table::{ColumnPriority, SortColumn};

// Why: the column set, its labels, its alignment class, the one-line
// explanation each header carries and the order it gives way as the table
// narrows. One list so the header row and the sort contract cannot drift apart.
const COLUMNS: [SortColumn; 8] = [
    SortColumn {
        key: "name",
        label: "User",
        class: "sp-col-user",
        hint: "Display name, falling back to the account id",
        priority: None,
    },
    SortColumn {
        key: "email",
        label: "Email",
        class: "",
        hint: "The address the directory vouches for",
        priority: Some(ColumnPriority::Tertiary),
    },
    SortColumn {
        key: "roles",
        label: "Roles",
        class: "sp-col-roles",
        hint: "Flat, additive role grants on the account",
        priority: None,
    },
    SortColumn {
        key: "groups",
        label: "Belongs to",
        class: "",
        hint: "Groups the directory placed this account in, then the projects it is attributed to",
        priority: Some(ColumnPriority::Tertiary),
    },
    SortColumn {
        key: "seen",
        label: "Last seen",
        class: "sp-table__cell--date",
        hint: "Latest gateway request or console activity; blank means never",
        priority: Some(ColumnPriority::Secondary),
    },
    SortColumn {
        key: "cost",
        label: "Cost",
        class: "sp-table__cell--num",
        hint: "Gateway spend over the last 30 days",
        priority: None,
    },
    SortColumn {
        key: "requests",
        label: "Requests",
        class: "sp-table__cell--num",
        hint: "Gateway requests over the last 30 days",
        priority: Some(ColumnPriority::Tertiary),
    },
    SortColumn {
        key: "status",
        label: "Status",
        class: "sp-col-status",
        hint: "Whether the account may sign in",
        priority: None,
    },
];

pub(super) fn build_sort_headers(url: &RosterUrlState, sort: RosterSort) -> Vec<SortHeaderView> {
    let prefix = url.link_prefix(&["sort", "dir", "page"]);
    COLUMNS
        .into_iter()
        .filter(|col| RosterSort::COLUMNS.contains(&col.key))
        .map(|col| {
            let active = col.key == sort.column;
            // Why: an active column toggles; an inactive one opens largest-first
            // (and newest-first for a date), which is what an operator scans for.
            let next_dir = if active && sort.descending {
                "asc"
            } else {
                "desc"
            };
            SortHeaderView {
                label: col.label,
                class: col.class,
                hint: col.hint,
                url: format!("{prefix}sort={}&dir={next_dir}", col.key),
                active,
                aria_sort: aria_sort(active, sort.descending),
                indicator: indicator(active, sort.descending),
                priority: col.priority,
            }
        })
        .collect()
}

const fn aria_sort(active: bool, descending: bool) -> &'static str {
    if !active {
        return "none";
    }
    if descending {
        "descending"
    } else {
        "ascending"
    }
}

const fn indicator(active: bool, descending: bool) -> &'static str {
    if !active {
        return "";
    }
    if descending { "▾" } else { "▴" }
}
