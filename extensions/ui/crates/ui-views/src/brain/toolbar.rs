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
use super::model::{BrainLayout, BrainPage, FactState, FilterChip, Place};
use super::strings::BrainWords as W;
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::touch_target;
use crate::transcript::RowRef;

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
                .size(ChipSize::Md)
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
                .size(ChipSize::Md)
                .selected(page.topic.as_deref() == Some(topic.id.as_str()))
                .size_class(size)
                .on_press(move |state: &mut S| send(state, BrainIntent::Topic(at.clone())))
                .build(t)
                .min_h(touch_target(t, size))
        })
        .collect()
}

fn filter<S: 'static>(
    t: &Tokens,
    chip: &FilterChip,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let id = chip.id.clone();
    let label = FactState::from_key(chip.id.as_str()).map_or_else(
        || chip.label.clone(),
        |s| strings::status(locale, s).to_owned(),
    );
    Chip::new(format!("filter-{}", chip.id.as_str()), label)
        .size(ChipSize::Md)
        .selected(chip.on)
        .size_class(size)
        .on_press(move |state: &mut S| send(state, BrainIntent::ToggleFilter(id.clone())))
        .build(t)
        .min_h(touch_target(t, size))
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
    let statuses = page
        .filters
        .iter()
        .map(|chip| filter(t, chip, (size, locale), send));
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
        .children(
            kinds
                .into_iter()
                .chain(statuses)
                .chain(topic_chips(t, page, size, send)),
        );
    col()
        .key("brain-find-area")
        .w_full()
        .gap(t.layout.space.xs)
        .child(bar)
        .child(chips)
}
