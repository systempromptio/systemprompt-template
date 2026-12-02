//! The order a picker lists its items in: the kit's subsequence ranking over
//! label and group with the matched characters kept, grouped where each
//! group's best item ranked; with no query, the recently used first under
//! their own heading, then the rest in the host's order, the "Other" group
//! last.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::palette::{Line, PaletteEntry, lines, rank};

use super::PickerItem;
use super::strings::PickWords;

/// A line of a picker's list: a group's heading, or an item (its index in
/// the host's list) with the label characters the query matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ranked {
    Header(String),
    Row { item: usize, matched: Vec<usize> },
}

#[must_use]
pub fn ranked(items: &[PickerItem], query: &str) -> Vec<Ranked> {
    ranked_in(Locale::En, items, query)
}

// Why: an item's group is "Other" in whichever language built the list.
fn other(group: &str) -> bool {
    Locale::ALL
        .into_iter()
        .any(|l| group == PickWords::Other.text(l))
}

// Why: the ranking with the recently used heading in `l`.
pub(crate) fn ranked_in(l: Locale, items: &[PickerItem], query: &str) -> Vec<Ranked> {
    let empty = query.trim().is_empty();
    let mut order: Vec<usize> = (0..items.len()).collect();
    if empty {
        order.sort_by_key(|&i| {
            (
                items[i].recent.is_none(),
                items[i].recent.unwrap_or_default(),
                other(&items[i].group),
                i,
            )
        });
    }
    let entries: Vec<PaletteEntry> = order
        .iter()
        .map(|&i| {
            let item = &items[i];
            let group = if empty && item.recent.is_some() {
                PickWords::Recent.text(l)
            } else {
                item.group.as_str()
            };
            PaletteEntry::new(item.id.as_str(), item.label.clone(), group)
        })
        .collect();
    lines(&entries, rank(&entries, query))
        .into_iter()
        .map(|line| match line {
            Line::Header(group) => Ranked::Header(group),
            Line::Row(hit) => Ranked::Row {
                item: order[hit.index],
                matched: hit.matched,
            },
        })
        .collect()
}
