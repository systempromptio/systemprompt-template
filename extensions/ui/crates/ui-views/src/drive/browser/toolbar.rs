//! The browser's head: the scopes' line, where the bulk bar stands at the
//! same height while documents are selected, then one toolbar line with the
//! search at its leading edge and, at its trailing edge, the Type and Owner
//! filters as menu buttons naming what is chosen, the order as a labelled
//! menu button and list or grid as one segmented control. Inside a folder
//! the path leads it.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::multiselect::{MultiPick, Pick};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::super::states::button;
use super::edits::bulk;
use super::items::type_word;
use super::menus::sort_menu;
use super::model::{BrowserFilters, BrowserLayout, BrowserPage, DocType, FilterMenu};
use super::scopes::{place, scopes, search};
use super::strings::BrowserWords as W;
use super::{BrowserHost, BrowserInput, BrowserIntent};

// Why: one segmented control, as the scopes are; at Compact each segment is
// a full touch target tall.
fn layout<S: 'static>(t: &Tokens, page: &BrowserPage, host: BrowserHost<S>, size: SizeClass) -> El {
    let send = host.send;
    let l = page.locale;
    let current = match page.layout {
        BrowserLayout::List => 0,
        BrowserLayout::Grid => 1,
    };
    let options = vec![
        W::LayoutList.text(l).to_owned(),
        W::LayoutGrid.text(l).to_owned(),
    ];
    let mut control =
        SegmentedProps::new("browser-layout", W::Layout.text(l), options).selected(Some(current));
    if size.is_compact() {
        control = control.touch();
    }
    control.view(t, move |s: &mut S, index: usize| {
        if index != current {
            send(s, BrowserIntent::ToggleLayout);
        }
    })
}

// Why: a filter's choices as value and label, Type's from the kinds and
// Owner's from the people the list names.
fn choices(page: &BrowserPage, which: FilterMenu) -> Vec<(String, String)> {
    match which {
        FilterMenu::Type => DocType::ALL
            .iter()
            .map(|kind| {
                (
                    kind.value().to_owned(),
                    type_word(*kind).text(page.locale).to_owned(),
                )
            })
            .collect(),
        FilterMenu::Owner => page
            .owners
            .iter()
            .map(|name| (name.clone(), name.clone()))
            .collect(),
    }
}

fn picked(filters: &BrowserFilters, which: FilterMenu) -> &Pick {
    match which {
        FilterMenu::Type => &filters.types,
        FilterMenu::Owner => &filters.owners,
    }
}

fn picked_mut(filters: &mut BrowserFilters, which: FilterMenu) -> &mut Pick {
    match which {
        FilterMenu::Type => &mut filters.types,
        FilterMenu::Owner => &mut filters.owners,
    }
}

const fn field(which: FilterMenu) -> (W, &'static str) {
    match which {
        FilterMenu::Type => (W::FilterType, "browser-filter-type"),
        FilterMenu::Owner => (W::FilterOwner, "browser-filter-owner"),
    }
}

// Why: an unfiltered button is its field alone ("Type"); a filter in force
// is named on it ("Type: Document", "Owner: 2 chosen"), so it reads without
// opening it.
fn shown(locale: Locale, word: W, pick: &Pick, choices: &[(String, String)]) -> String {
    let value = match pick {
        Pick::All => return word.text(locale).to_owned(),
        Pick::Some(values) if values.len() == 1 => choices
            .iter()
            .find(|(value, _)| value == &values[0])
            .map_or_else(|| values[0].clone(), |(_, label)| label.clone()),
        Pick::Some(values) => {
            W::FilterSome.say(locale, &[("count", values.len().to_string().as_str())])
        },
    };
    W::FilterValue.say(
        locale,
        &[("field", word.text(locale)), ("value", value.as_str())],
    )
}

fn filter_menu<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    (host, size): (BrowserHost<S>, SizeClass),
    which: FilterMenu,
    layer: &mut Vec<El>,
) -> El {
    let locale = page.locale;
    let BrowserHost { send, filters, .. } = host;
    let (word, key) = field(which);
    let list = choices(page, which);
    let pick = picked(&page.filters, which);
    let open = page.filters.menu == Some(which);
    let label = shown(locale, word, pick, &list);
    let trigger = button(
        t,
        &ButtonProps::new(key, label.clone()).kind(ButtonKind::Secondary),
        size,
        move |s: &mut S| {
            let held = filters(s);
            held.menu = if held.menu == Some(which) {
                None
            } else {
                Some(which)
            };
        },
    )
    .expanded(open);
    let model = MultiPick::new(list.iter().map(|(value, _)| value.clone()).collect(), true);
    let mut menu = Menu::new(format!("{key}-menu"), word.text(locale), trigger)
        .open(open)
        .row_height(
            size.is_compact()
                .then(|| super::super::touch_target(t, size)),
        )
        .on_close(move |s: &mut S| filters(s).menu = None);
    for (value, name) in list {
        let on = model.is_picked(pick, &value);
        let model = model.clone();
        let item = MenuItem::new(format!("{key}-{value}"), name)
            .checked(on)
            .on_select(move |s: &mut S| {
                let held = filters(s);
                let next = model.toggled(picked(held, which), &value);
                *picked_mut(held, which) = next;
                send(s, BrowserIntent::Refilter);
            });
        menu = menu.item(item);
    }
    menu.build(t, layer)
}

// Why: a filter in force keeps its clear beside the filters.
fn clear<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
) -> Option<El> {
    let send = host.send;
    page.filtered().then(|| {
        button(
            t,
            &ButtonProps::new("browser-clear-filters", W::ClearFilters.text(page.locale))
                .kind(ButtonKind::Ghost),
            size,
            move |s: &mut S| send(s, BrowserIntent::ClearFilters),
        )
    })
}

// Why: one line: the search at the leading edge and the controls at the
// trailing edge on its baseline; the search never drops under the controls.
// At Compact the search keeps a line of its own and the controls wrap.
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
    let mut controls = row()
        .key("browser-toolbar-trailing")
        .role("group")
        .label(W::Filters.text(page.locale))
        .gap(s.xs)
        .center_y()
        .child(filter_menu(t, page, (host, size), FilterMenu::Type, layer))
        .child(filter_menu(t, page, (host, size), FilterMenu::Owner, layer))
        .children(clear(t, page, host, size))
        .child(sort_menu(t, page, (size, host.send), layer))
        .child(layout(t, page, host, size));
    if size.is_compact() {
        controls = controls.grow(1.0).shrink().min_w(s.none).wrap();
    }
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
    col()
        .key("browser-head")
        .w_full()
        .gap(t.layout.space.sm)
        .children(place(t, page, host, size))
        .child(turn(t, page, host, size))
        .children(
            size.is_compact()
                .then(|| search(t, page, (input, host), size)),
        )
        .child(bar(t, (page, input), host, size, layer))
}
