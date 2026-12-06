//! The Drive's tree: a search field and the sort over a virtual list of
//! entries that builds only the rows near the view, so a folder of thousands
//! scrolls with a bounded number mounted. Opening a folder inserts its
//! children in place, the rows below moving down on the disclosure token.

use std::borrow::Cow;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, GrowthSpec, ScrollSpec, col, row};

use super::model::DrivePage;
use super::strings::DrivePageWords as W;
use super::{DriveHost, DriveIntent, row as entry, strings};
use crate::look;

pub const TREE_KEY: &str = "drive-tree";
pub(crate) const SEARCH_KEY: &str = "drive-search";

// Why: up to this many rows the tree is plain children, so an open moves
// the rows below on the disclosure token; past it the list is virtual and
// builds only the rows near the view, as a large folder needs.
const VIRTUAL_FROM: usize = 200;

// Why: the narrowest the search field gets, in tall rows, before the sort
// wraps under it rather than squeezing it at pane width.
const SEARCH_ROWS: f32 = 6.0;

pub(super) fn toolbar<S: 'static>(
    t: &Tokens,
    page: &DrivePage,
    search: &systemprompt_ui_components::theme::rune::TextEdit,
    host: DriveHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let locale = page.locale;
    let send = host.send;
    let field = TextFieldProps::new(SEARCH_KEY, W::Search.text(locale))
        .placeholder(W::SearchHint.text(locale))
        .labelless()
        .view_with(t, search, host.search, |input| {
            input.on_submit(move |state: &mut S, _| send(state, DriveIntent::Search))
        })
        .grow(1.0)
        .min_w(t.layout.row_tall * SEARCH_ROWS)
        .min_h(entry::height(t, size));
    let sort = ButtonProps::new("drive-sort", strings::sort_label(locale, page.sort))
        .kind(ButtonKind::Ghost)
        .view(t, move |state: &mut S| send(state, DriveIntent::CycleSort))
        .min_h(look::control_height(t, size).max(entry::height(t, size)));
    row()
        .key("drive-toolbar")
        .role("search")
        .label(W::Search.text(locale))
        .w_full()
        .gap(s.xs)
        .center_y()
        .flex_wrap()
        .child(field)
        .child(sort)
}

pub(super) fn tree<S: 'static>(
    t: &'static Tokens,
    page: &DrivePage,
    host: DriveHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let DriveHost { read, send, .. } = host;
    let locale = page.locale;
    let growth = GrowthSpec {
        spring: t.motion.disclosure,
        ..GrowthSpec::default()
    };
    let rows = col().key("drive-rows").w_full();
    let rows = if page.entries.len() < VIRTUAL_FROM {
        rows.children(page.entries.iter().map(|e| {
            let selected = page.selected.as_ref() == Some(&e.id);
            entry::entry(t, e, selected, (size, locale), send)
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
                        entry::entry(t, e, selected, (size, page.locale), send)
                    })
                },
            )
            .virtual_rows_version(page.version)
    };
    col()
        .key(TREE_KEY)
        .role("tree")
        .label(W::Tree.text(locale))
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .focus_group()
        .child(rows)
}
