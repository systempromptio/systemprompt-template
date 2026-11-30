//! The Drive's tree: a search field and the sort over a virtual list of
//! entries that builds only the rows near the view, so a folder of thousands
//! scrolls with a bounded number mounted. Opening a folder inserts its
//! children in place, the rows below moving down on the disclosure token.

use std::borrow::Cow;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, GrowthSpec, ScrollSpec, col, row};
use systemprompt_ui_components::theme::rune_kit::TextInput;

use super::model::DrivePage;
use super::{DriveHost, DriveIntent, row as entry, strings};
use crate::look;

pub const TREE_KEY: &str = "drive-tree";
pub const SEARCH_KEY: &str = "drive-search";

// Why: up to this many rows the tree is plain children, so an open moves
// the rows below on the disclosure token; past it the list is virtual and
// builds only the rows near the view, as a large folder needs.
const VIRTUAL_FROM: usize = 200;

// Why: the depth of the elder siblings a revealed child counts back over
// for its stagger; past it the theme's cap holds anyway.
const STAGGER_REACH: usize = 8;

pub(super) fn toolbar<S: 'static>(
    t: &Tokens,
    page: &DrivePage,
    search: &systemprompt_ui_components::theme::rune::TextEdit,
    host: DriveHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let field = TextInput::new(search)
        .label(strings::SEARCH)
        .placeholder(strings::SEARCH_HINT)
        .width(None)
        .on_edit(host.search)
        .on_submit(move |state: &mut S, _| send(state, DriveIntent::Search))
        .build(&t.kit)
        .key(SEARCH_KEY)
        .grow(1.0)
        .min_h(entry::height(t, size));
    let sort = ButtonProps::new("drive-sort", strings::sort_label(page.sort))
        .kind(ButtonKind::Ghost)
        .view(t, move |state: &mut S| send(state, DriveIntent::CycleSort))
        .min_h(look::control_height(t, size).max(entry::height(t, size)));
    row()
        .key("drive-toolbar")
        .role("search")
        .label(strings::SEARCH)
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(field)
        .child(sort)
}

// Why: the run of same-depth rows before this one under the same parent,
// which is the child's place in its reveal.
fn sibling_index(page: &DrivePage, i: usize) -> Option<usize> {
    let depth = page.entries.get(i)?.depth;
    if depth == 0 {
        return None;
    }
    let mut n = 0;
    for back in page.entries[..i].iter().rev().take(STAGGER_REACH) {
        if back.depth < depth {
            break;
        }
        if back.depth == depth {
            n += 1;
        }
    }
    Some(n)
}

pub(super) fn tree<S: 'static>(
    t: &'static Tokens,
    page: &DrivePage,
    host: DriveHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let DriveHost { read, send, .. } = host;
    let growth = GrowthSpec {
        spring: t.motion.disclosure,
        ..GrowthSpec::default()
    };
    let rows = col().key("drive-rows").w_full();
    let rows = if page.entries.len() < VIRTUAL_FROM {
        rows.children(page.entries.iter().enumerate().map(|(i, e)| {
            let selected = page.selected.as_ref() == Some(&e.id);
            entry::entry(t, e, (selected, sibling_index(page, i)), size, send)
        }))
    } else {
        rows.growth(growth)
            .virtual_rows(
                page.entries.len(),
                entry::height(t, size),
                // Why: a virtual row is keyed by this, so it is the row's own key.
                move |s: &S, i| {
                    Cow::Owned(
                        read(s)
                            .entries
                            .get(i)
                            .map_or_else(String::new, |e| entry::entry_key(e.id.as_str())),
                    )
                },
                move |s: &S, i| {
                    let page = read(s);
                    page.entries.get(i).map_or_else(col, |e| {
                        let selected = page.selected.as_ref() == Some(&e.id);
                        entry::entry(t, e, (selected, sibling_index(page, i)), size, send)
                    })
                },
            )
            .virtual_rows_version(page.version)
    };
    col()
        .key(TREE_KEY)
        .role("tree")
        .label(strings::TREE)
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .focus_group()
        .child(rows)
}
