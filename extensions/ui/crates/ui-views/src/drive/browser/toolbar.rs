//! The browser's head: the scopes' line, where the bulk bar stands at the
//! same height while documents are selected, then one toolbar line with the
//! search at its leading edge and the filter switch, the order and list or
//! grid at its trailing edge. Inside a folder the path leads it, and the
//! type and owner filters unfold under it on the kit's multiselect.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::multiselect::{MultiChoice, MultiSelect, Pick};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, col, row};

use super::super::states::button;
use super::edits::bulk;
use super::items::{touch, type_word};
use super::menus::sort_menu;
use super::model::{BrowserLayout, BrowserPage, DocType};
use super::scopes::{place, scopes, search};
use super::strings::BrowserWords as W;
use super::{BrowserHost, BrowserInput, BrowserIntent};

fn layout<S: 'static>(t: &Tokens, page: &BrowserPage, host: BrowserHost<S>, size: SizeClass) -> El {
    let send = host.send;
    let l = page.locale;
    let one = |key: &str, glyph: &'static Icon, word: W, shows: BrowserLayout| {
        let on = page.layout == shows;
        let pressed = IconButtonProps::new(key.to_owned(), glyph, word.text(l))
            .kind(IconButtonKind::Ghost)
            .pressed(on)
            .view(t, move |s: &mut S| {
                if !on {
                    send(s, BrowserIntent::ToggleLayout);
                }
            });
        touch(t, pressed, size)
    };
    row()
        .key("browser-layout")
        .role("group")
        .label(W::Layout.text(l))
        .gap(t.layout.space.xxs)
        .center_y()
        .child(one(
            "browser-layout-list",
            &glyphs::VIEW_LIST,
            W::ViewList,
            BrowserLayout::List,
        ))
        .child(one(
            "browser-layout-grid",
            &glyphs::VIEW_GRID,
            W::ViewGrid,
            BrowserLayout::Grid,
        ))
}

fn choices(locale: Locale) -> Vec<MultiChoice> {
    DocType::ALL
        .iter()
        .map(|kind| MultiChoice {
            value: kind.value().to_owned(),
            label: type_word(*kind).text(locale).to_owned(),
        })
        .collect()
}

fn filters<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let BrowserHost { send, filters, .. } = host;
    let types = MultiSelect::new(
        "browser-filter-type",
        W::FilterType.text(locale),
        choices(locale),
    )
    .all_default(true)
    .locale(locale)
    .size_class(size)
    .view(t, &page.filters.types, move |s: &mut S, pick: Pick| {
        filters(s).types = pick;
        send(s, BrowserIntent::Refilter);
    });
    let people = page
        .owners
        .iter()
        .map(|name| MultiChoice {
            value: name.clone(),
            label: name.clone(),
        })
        .collect();
    let owners = MultiSelect::new("browser-filter-owner", W::FilterOwner.text(locale), people)
        .all_default(true)
        .locale(locale)
        .size_class(size)
        .view(t, &page.filters.owners, move |s: &mut S, pick: Pick| {
            filters(s).owners = pick;
            send(s, BrowserIntent::Refilter);
        });
    if size.is_compact() {
        col().w_full()
    } else {
        row().w_full()
    }
    .key("browser-filter-fields")
    .gap(t.layout.space.md)
    .child(types.grow(1.0))
    .child(owners.grow(1.0))
}

// Why: the filters fold behind one switch, as the web Drive's filter menu
// does, so the list keeps the height; a filter in force keeps its clear.
fn filter_switches<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
) -> Vec<El> {
    let locale = page.locale;
    let send = host.send;
    let mut out = vec![
        button(
            t,
            &ButtonProps::new("browser-filter", W::Filters.text(locale)).kind(ButtonKind::Ghost),
            size,
            move |s: &mut S| send(s, BrowserIntent::ToggleFilters),
        )
        .expanded(page.open.filters),
    ];
    if page.filtered() {
        out.push(button(
            t,
            &ButtonProps::new("browser-clear-filters", W::ClearFilters.text(locale))
                .kind(ButtonKind::Ghost),
            size,
            move |s: &mut S| send(s, BrowserIntent::ClearFilters),
        ));
    }
    out
}

// Why: one line: the search at the leading edge and the controls at the
// trailing edge on its baseline; the line never wraps, so the search never
// drops under the controls. At Compact the search keeps a line of its own.
fn bar<S: 'static>(
    t: &Tokens,
    (page, input): (&BrowserPage, &BrowserInput<'_>),
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let lead = if size.is_compact() {
        row().grow(1.0)
    } else {
        row()
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .child(search(t, page, (input, host), size))
    };
    let controls = row()
        .key("browser-toolbar-trailing")
        .gap(s.xs)
        .center_y()
        .children(filter_switches(t, page, host, size))
        .child(sort_menu(t, page, (size, host.send), layer))
        .child(layout(t, page, host, size));
    row()
        .key("browser-toolbar")
        .role("toolbar")
        .label(W::Toolbar.text(page.locale))
        .w_full()
        .min_h(size.bar_height(t))
        .gap(s.sm)
        .center_y()
        .child(lead.key("browser-toolbar-search"))
        .child(controls)
}

// Why: the scopes' line and the bulk bar a selection brings take turns in
// one place of one height, so the rows under them never move when the
// first row is picked.
fn turn<S: 'static>(t: &Tokens, page: &BrowserPage, host: BrowserHost<S>, size: SizeClass) -> El {
    let line = bulk(t, page, size, host.send).unwrap_or_else(|| {
        row()
            .key("browser-scopes-line")
            .w_full()
            .center_y()
            .child(scopes(t, page, host, size))
    });
    if size.is_compact() {
        line.min_h(size.bar_height(t))
    } else {
        line.h(size.bar_height(t))
    }
}

pub(super) fn head<S: 'static>(
    t: &Tokens,
    (page, input): (&BrowserPage, &BrowserInput<'_>),
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let mut group = col()
        .key("browser-head")
        .w_full()
        .gap(t.layout.space.sm)
        .children(place(t, page, host, size))
        .child(turn(t, page, host, size))
        .children(
            size.is_compact()
                .then(|| search(t, page, (input, host), size)),
        )
        .child(bar(t, (page, input), host, size, layer));
    if page.open.filters {
        group = group.child(
            col()
                .key("browser-filters")
                .role("group")
                .label(W::Filters.text(page.locale))
                .w_full()
                .child(filters(t, page, host, size)),
        );
    }
    group
}
