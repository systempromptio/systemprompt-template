//! The row above the facts: search, kinds, translated status chips and the list
//! or cards switch.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::multiselect::Pick;
use systemprompt_ui_components::page::Toolbar;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};

use super::facts::FACT_SEARCH_KEY;
use super::model::{BrainLayout, BrainPage, FactState, Place};
use super::strings::{BrainWords as W, MoreWords as M};
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::touch_target;
use crate::transcript::RowRef;

pub(super) const ALL_STATUSES: &str = "all";

fn kinds_of(page: &BrainPage) -> Vec<(&str, &str)> {
    if !page.kind_list.is_empty() {
        return page
            .kind_list
            .iter()
            .map(|k| (k.id.as_str(), k.name.as_str()))
            .collect();
    }
    let mut kinds: Vec<(&str, &str)> = page
        .facts
        .ready()
        .into_iter()
        .flatten()
        .map(|f| (f.kind.as_str(), f.kind_name.as_str()))
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    kinds
}

fn toggled(pick: &Pick, kind: &str) -> Pick {
    match pick {
        Pick::All => Pick::Some(vec![kind.to_owned()]),
        Pick::Some(picked) if picked.iter().any(|k| k == kind) => {
            let rest: Vec<String> = picked.iter().filter(|k| *k != kind).cloned().collect();
            if rest.is_empty() {
                Pick::All
            } else {
                Pick::Some(rest)
            }
        },
        Pick::Some(picked) => {
            let mut more = picked.clone();
            more.push(kind.to_owned());
            Pick::Some(more)
        },
    }
}

fn kind_chips<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    kinds_of(page)
        .into_iter()
        .map(|(kind, name)| {
            let next = toggled(&page.kinds, kind);
            let on = matches!(&page.kinds, Pick::Some(picked) if picked.iter().any(|k| k == kind));
            Chip::new(format!("kind-filter-{kind}"), name)
                .size(ChipSize::Sm)
                .selected(on)
                .size_class(size)
                .on_press(move |state: &mut S| send(state, BrainIntent::Kinds(next.clone())))
                .build(t)
                .min_h(touch_target(t, size))
        })
        .collect()
}

fn topic_chips<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    page.topics
        .iter()
        .map(|topic| {
            let at = RowRef(topic.id.clone());
            Chip::new(format!("topic-filter-{}", topic.id), topic.name.clone())
                .size(ChipSize::Sm)
                .selected(page.topic.as_deref() == Some(topic.id.as_str()))
                .size_class(size)
                .on_press(move |state: &mut S| send(state, BrainIntent::Topic(at.clone())))
                .build(t)
                .min_h(touch_target(t, size))
        })
        .collect()
}

fn status_count(page: &BrainPage, state: Option<FactState>) -> u32 {
    let n = page.facts.ready().map_or(0, |facts| {
        facts
            .iter()
            .filter(|f| state.is_none_or(|s| f.status == s))
            .count()
    });
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn status_group<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let none_on = page.filters.iter().all(|c| !c.on);
    let mut all = Chip::new("filter-all", M::AllStatuses.text(locale))
        .size(ChipSize::Sm)
        .selected(none_on)
        .size_class(size)
        .on_press(move |state: &mut S| {
            send(
                state,
                BrainIntent::ToggleFilter(RowRef(ALL_STATUSES.to_owned())),
            );
        });
    if page.facts.ready().is_some() {
        all = all.count(status_count(page, None));
    }
    let all = all.build(t);
    let chips = page.filters.iter().filter_map(|chip| {
        let state = FactState::from_key(chip.id.as_str())?;
        let count = status_count(page, Some(state));
        if count == 0 && !chip.on {
            return None;
        }
        let id = chip.id.clone();
        Some(
            Chip::new(
                format!("filter-{}", chip.id.as_str()),
                strings::status(locale, state),
            )
            .size(ChipSize::Sm)
            .selected(chip.on)
            .count(count)
            .size_class(size)
            .on_press(move |s: &mut S| send(s, BrainIntent::ToggleFilter(id.clone())))
            .build(t),
        )
    });
    row()
        .key("brain-status")
        .role("radiogroup")
        .label(W::Status.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .child(all)
        .children(chips)
}

pub(super) fn toolbar<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    edit: &TextEdit,
    host: BrainHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let send = host.send;
    let field = TextFieldProps::new(FACT_SEARCH_KEY, W::Search.text(locale))
        .labelless()
        .placeholder(W::SearchHint.text(locale))
        .view_with(t, edit, host.search, |input| {
            input.on_submit(move |state: &mut S, _| send(state, BrainIntent::Search))
        })
        .min_h(touch_target(t, size));
    let kinds = kind_chips(t, page, size, send);
    let options = BrainLayout::LISTED
        .iter()
        .map(|layout| strings::layout(locale, *layout).to_owned())
        .collect();
    let shown_as = if page.layout == BrainLayout::List {
        BrainLayout::List
    } else {
        BrainLayout::Cards
    };
    let picked = BrainLayout::LISTED.iter().position(|l| *l == shown_as);
    let layouts = SegmentedProps::new("brain-layout", W::View.text(locale), options)
        .selected(picked)
        .view(t, move |state: &mut S, index: usize| {
            if let Some(layout) = BrainLayout::LISTED.get(index) {
                send(state, BrainIntent::Show(*layout));
            }
        });
    let bar = Toolbar::new("brain-find")
        .search(field)
        .size_class(size)
        .locale(locale);
    let bar = if page.place == Place::Pane {
        bar.build(t)
    } else {
        bar.segmented(layouts).build(t)
    };
    let chips = row()
        .key("brain-filters")
        .role("group")
        .label(W::Filters.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(kinds.into_iter().chain(topic_chips(t, page, size, send)));
    col()
        .key("brain-find-area")
        .w_full()
        .gap(t.layout.space.xs)
        .child(bar)
        .child(status_group(t, page, (size, locale), send))
        .child(chips)
}
