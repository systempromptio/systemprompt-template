//! The browser's head: the scopes and the search, the open folder with the
//! way up, New, Upload, list or grid, the order, and the type and owner
//! filters on the kit's multiselect.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::multiselect::{MultiChoice, MultiSelect, Pick};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::super::states::button;
use super::items::{touch, type_word};
use super::menus::new_menu;
use super::model::{BrowserLayout, BrowserPage, BrowserSort, DocType};
use super::scopes::{place, scopes, search};
use super::strings::BrowserWords as W;
use super::{BrowserHost, BrowserInput, BrowserIntent};

const fn sort_word(sort: BrowserSort) -> W {
    match sort {
        BrowserSort::Updated => W::SortUpdated,
        BrowserSort::Name => W::SortName,
        BrowserSort::Type => W::SortType,
    }
}

fn actions<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let locale = page.locale;
    let send = host.send;
    let (glyph, label) = match page.layout {
        BrowserLayout::List => (&glyphs::GRID, W::ViewGrid),
        BrowserLayout::Grid => (&glyphs::MENU, W::ViewList),
    };
    let layout = IconButtonProps::new("browser-layout", glyph, label.text(locale))
        .kind(IconButtonKind::Ghost)
        .view(t, move |s: &mut S| send(s, BrowserIntent::ToggleLayout));
    let layout = touch(t, layout, size);
    let order = W::SortBy.say(locale, &[("order", sort_word(page.sort).text(locale))]);
    let sort = button(
        t,
        &ButtonProps::new("browser-sort", order).kind(ButtonKind::Ghost),
        size,
        move |s: &mut S| send(s, BrowserIntent::CycleSort),
    );
    let upload = IconButtonProps::new(
        "browser-upload",
        &kit_glyphs::ARROW_RIGHT,
        W::Upload.text(locale),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, move |s: &mut S| send(s, BrowserIntent::Upload));
    let upload = touch(t, upload, size);
    row()
        .key("browser-actions")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .wrap()
        .child(new_menu(t, page, (size, send), layer))
        .child(upload)
        .child(row().grow(1.0))
        .child(sort)
        .child(layout)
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

// Why: the filters fold behind one button, as DynWork's filter menu does,
// so the list keeps the height; a filter in force keeps its clear button.
fn filter_bar<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let send = host.send;
    let mut line = row().gap(t.layout.space.xs).center_y().child(
        button(
            t,
            &ButtonProps::new("browser-filter", W::Filters.text(locale)).kind(ButtonKind::Ghost),
            size,
            move |s: &mut S| send(s, BrowserIntent::ToggleFilters),
        )
        .expanded(page.filters_open),
    );
    if page.filtered() {
        line = line.child(button(
            t,
            &ButtonProps::new("browser-clear-filters", W::ClearFilters.text(locale))
                .kind(ButtonKind::Ghost),
            size,
            move |s: &mut S| send(s, BrowserIntent::ClearFilters),
        ));
    }
    let mut group = col()
        .key("browser-filters")
        .role("group")
        .label(W::Filters.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .child(line);
    if page.filters_open {
        group = group.child(filters(t, page, host, size));
    }
    group
}

pub(super) fn head<S: 'static>(
    t: &Tokens,
    (page, input): (&BrowserPage, &BrowserInput<'_>),
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let find = row()
        .key("browser-find")
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .wrap()
        .child(scopes(t, page, host, size))
        .child(search(t, page, (input, host), size));
    col()
        .key("browser-head")
        .w_full()
        .gap(t.layout.space.sm)
        .child(find)
        .children(place(t, page, host, size))
        .child(actions(t, page, host, size, layer))
        .child(filter_bar(t, page, host, size))
}
