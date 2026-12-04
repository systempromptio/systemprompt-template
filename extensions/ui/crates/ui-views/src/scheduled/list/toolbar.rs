//! The bar over the list: the title and New task, the tabs, the search, the
//! state and owner filter chips, and the bulk bar while rows are selected.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::multiselect::{MultiChoice, MultiPick, Pick};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography;

use super::owners;
use crate::governance::touch_height;
use crate::scheduled::model::{PageChrome, ScheduledList, ScheduledTab, StatusFilter};
use crate::scheduled::strings::{ScheduledWords as W, count, tab_key, word, word_at};
use crate::scheduled::{Dispatch, ScheduledHost, ScheduledIntent};

pub const SCHEDULED_SEARCH_KEY: &str = "scheduled-search";
pub const SCHEDULED_TABS_KEY: &str = "scheduled-tabs";

type Cx = (SizeClass, Locale);

// Why: where the host's bar holds the title and New task the page draws
// neither again.
pub(crate) fn title_bar<S: 'static>(
    t: &Tokens,
    (size, l): Cx,
    chrome: PageChrome,
    send: Dispatch<S>,
) -> Option<El> {
    let new = ButtonProps::new("scheduled-new", word_at(l, size, W::NewTask))
        .kind(ButtonKind::Primary)
        .view(t, move |s: &mut S| send(s, ScheduledIntent::NewTask))
        .min_h(touch_height(t, size));
    let bar = row()
        .key("scheduled-title-bar")
        .w_full()
        .gap(t.layout.space.sm)
        .center_y();
    match chrome {
        PageChrome::Host => None,
        PageChrome::InPage => Some(
            bar.child(
                typography::page_title(t, size, word(l, W::Title))
                    .key("scheduled-title")
                    .role("heading")
                    .grow(1.0)
                    .shrink(),
            )
            .child(new),
        ),
    }
}

// Why: a strip of chips wraps where there is room for its lines and is
// one line that scrolls sideways at Compact, its cut edge fading so the
// chips past it read as more to reach and the last scrolls clear of it.
fn strip(t: &Tokens, el: El, size: SizeClass) -> El {
    if size.is_compact() {
        let fade = t.layout.space.lg;
        el.scroll_x().scroll_edge_fade(fade).pr(fade)
    } else {
        el.flex_wrap()
    }
}

// Why: the tabs are the kit's selectable chips, which keep a touch target
// on a phone, where the segmented control draws under it.
pub(crate) fn tabs<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let l = model.locale;
    let tabs = row()
        .key(SCHEDULED_TABS_KEY)
        .role("tablist")
        .label(word(l, W::TabsLabel))
        .w_full()
        .gap(t.layout.space.xs);
    strip(t, tabs, size).children(ScheduledTab::ALL.into_iter().enumerate().map(|(i, tab)| {
        Chip::new(format!("scheduled-tab-{i}"), word_at(l, size, tab_key(tab)))
            .size(ChipSize::Md)
            .selected(tab == model.tab)
            .size_class(size)
            .on_press(move |s: &mut S| send(s, ScheduledIntent::ShowTab(tab)))
            .build(t)
            .min_h(touch_height(t, size))
    }))
}

fn state_choices(l: Locale) -> Vec<MultiChoice> {
    StatusFilter::ALL
        .into_iter()
        .map(|f| MultiChoice {
            value: f.value().to_owned(),
            label: word(l, filter_key(f)).to_owned(),
        })
        .collect()
}

const fn filter_key(f: StatusFilter) -> W {
    match f {
        StatusFilter::Active => W::FilterActive,
        StatusFilter::Paused => W::FilterPaused,
        StatusFilter::Failing => W::FilterFailing,
        StatusFilter::Running => W::FilterRunning,
    }
}

// Why: a filter is a row of the kit's selectable chips, never a block of
// switches under a heading; no chip selected means every value is shown.
fn picker<S: 'static>(
    t: &Tokens,
    (key, label, choices): (&str, &str, Vec<MultiChoice>),
    value: &Pick,
    size: SizeClass,
    (wrap, send): (fn(Pick) -> ScheduledIntent, Dispatch<S>),
) -> El {
    let pick = MultiPick::new(choices.iter().map(|c| c.value.clone()).collect(), true);
    let chip = if size.is_compact() {
        ChipSize::Md
    } else {
        ChipSize::Sm
    };
    let group = row()
        .key(key.to_owned())
        .role("group")
        .label(label.to_owned())
        .gap(t.layout.space.xs)
        .center_y();
    // Why: at Compact the groups share the one strip that scrolls.
    let group = if size.is_compact() {
        group
    } else {
        group.flex_wrap()
    };
    group.children(choices.into_iter().map(|c| {
        let next = pick.toggled(value, &c.value);
        let on = *value != Pick::All && pick.is_picked(value, &c.value);
        Chip::new(format!("{key}-{}", c.value), c.label)
            .size(chip)
            .selected(on)
            .size_class(size)
            .on_press(move |s: &mut S| send(s, wrap(next.clone())))
            .build(t)
            .min_h(touch_height(t, size))
    }))
}

pub(crate) fn filters<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    edit: &TextEdit,
    host: ScheduledHost<S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let search = TextFieldProps::new(SCHEDULED_SEARCH_KEY, word_at(l, size, W::Search))
        .labelless()
        .placeholder(word_at(l, size, W::Search));
    let search = if size.is_compact() {
        search.leading_icon(&kit_glyphs::SEARCH).soft()
    } else {
        search
    };
    let search = search
        .view_with(t, edit, host.search, |input| {
            input.on_submit(move |s: &mut S, _| send(s, ScheduledIntent::Search))
        })
        .min_h(touch_height(t, size));
    let owner_choices: Vec<MultiChoice> = owners(model)
        .into_iter()
        .map(|o| MultiChoice {
            value: o.clone(),
            label: o,
        })
        .collect();
    let states = picker(
        t,
        (
            "scheduled-filter-state",
            word(l, W::FilterStatus),
            state_choices(l),
        ),
        &model.states,
        size,
        (ScheduledIntent::PickStates, send),
    );
    let mut chips = strip(
        t,
        row()
            .key("scheduled-filters")
            .w_full()
            .gap(t.layout.space.md)
            .center_y(),
        size,
    )
    .child(states);
    if !owner_choices.is_empty() {
        chips = chips.child(picker(
            t,
            (
                "scheduled-filter-owner",
                word(l, W::FilterOwner),
                owner_choices,
            ),
            &model.owners,
            size,
            (ScheduledIntent::PickOwners, send),
        ));
    }
    col()
        .key("scheduled-find")
        .role("search")
        .label(word(l, W::Filters))
        .w_full()
        .gap(t.layout.space.sm)
        .child(search)
        .child(chips)
}

fn bulk_button<S: 'static>(
    t: &Tokens,
    (key, label, intent): (&str, &str, ScheduledIntent),
    danger: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let kind = if danger {
        ButtonKind::Danger
    } else {
        ButtonKind::Secondary
    };
    ButtonProps::new(format!("scheduled-bulk-{key}"), label)
        .kind(kind)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}

pub(crate) fn bulk_bar<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    if model.selected.is_empty() {
        return None;
    }
    let l = model.locale;
    let n = count(l, W::Selected, model.selected.len());
    let actions = [
        ("all", W::SelectAll, ScheduledIntent::SelectAll, false),
        (
            "pause",
            W::PauseSelected,
            ScheduledIntent::PauseSelected,
            false,
        ),
        (
            "resume",
            W::ResumeSelected,
            ScheduledIntent::ResumeSelected,
            false,
        ),
        (
            "delete",
            W::DeleteSelected,
            ScheduledIntent::AskDeleteSelected,
            true,
        ),
        (
            "clear",
            W::ClearSelection,
            ScheduledIntent::ClearSelection,
            false,
        ),
    ];
    Some(
        row()
            .key("scheduled-bulk")
            .role("toolbar")
            .label(word(l, W::Bulk))
            .w_full()
            .gap(t.layout.space.sm)
            .flex_wrap()
            .center_y()
            .child(
                typography::body_strong(t, size, n.clone())
                    .key("scheduled-bulk-count")
                    .label(n),
            )
            .children(actions.into_iter().map(|(key, words, intent, danger)| {
                bulk_button(t, (key, word(l, words), intent), danger, size, send)
            })),
    )
}
