//! The row above the graph: find a subject, the kind and the topic to show,
//! how far to look, the arrangement and fit, with the filters in force under
//! it.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::graph::{FocusDepth, LayoutKind};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::cards::small;
use super::graph_choices::{Choice, kind_choices, named, topic_choices};
use super::model::{BrainPage, GraphPicker};
use super::strings::{MoreWords as M, count};
use super::{BrainHost, BrainIntent, Dispatch};
use crate::drive::touch_target;
use crate::transcript::RowRef;

pub(super) const GRAPH_FIND_KEY: &str = "graph-find";
pub(super) const PICKER_KEY: &str = "graph-picker";
const FIND_SHARE: f32 = 1.5;
const PICKER_ROWS: f32 = 8.0;
const DEPTHS: [FocusDepth; 2] = [FocusDepth::One, FocusDepth::Two];
const LAYOUTS: [LayoutKind; 2] = [LayoutKind::Clustered, LayoutKind::Radial];

fn switch<S: 'static, T: Copy + PartialEq + 'static>(
    t: &Tokens,
    (key, label): (&str, M),
    (options, names, at): (&'static [T], Vec<String>, T),
    locale: Locale,
    (send, make): (Dispatch<S>, fn(T) -> BrainIntent),
) -> El {
    let picked = options.iter().position(|o| *o == at);
    SegmentedProps::new(key, label.text(locale), names)
        .selected(picked)
        .view(t, move |state: &mut S, index: usize| {
            if let Some(option) = options.get(index) {
                send(state, make(*option));
            }
        })
}


fn opener<S: 'static>(
    t: &Tokens,
    (key, words): (&str, String),
    (picker, open): (GraphPicker, bool),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let next = if open { None } else { Some(picker) };
    small(
        t,
        (
            key,
            &words,
            if open {
                ButtonKind::Secondary
            } else {
                ButtonKind::Ghost
            },
        ),
        (false, false),
        size,
        (send, BrainIntent::GraphPick(next)),
    )
}

fn picker<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (what, choices): (GraphPicker, &[Choice]),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let locale = page.locale;
    let (held, all, make): (Option<&str>, M, fn(RowRef) -> BrainIntent) = match what {
        GraphPicker::Kind => (
            page.subjects.kind.as_deref(),
            M::AllKinds,
            BrainIntent::GraphKind,
        ),
        GraphPicker::Topic => (
            page.subjects.topic.as_deref(),
            M::AllTopics,
            BrainIntent::GraphTopic,
        ),
    };
    let clear = held.map_or(BrainIntent::GraphPick(None), |id| {
        make(RowRef(id.to_owned()))
    });
    let mut list = col()
        .key(PICKER_KEY)
        .role("listbox")
        .label(match what {
            GraphPicker::Kind => M::KindPick.text(locale),
            GraphPicker::Topic => M::TopicPick.text(locale),
        })
        .w_full()
        .max_h(t.layout.row_tall * PICKER_ROWS)
        .scroll(ScrollSpec::default())
        .child(
            ListRow::new("graph-pick-all", all.text(locale))
                .selected(held.is_none())
                .size_class(size)
                .on_press(move |state: &mut S| send(state, clear.clone()))
                .build(t),
        );
    for choice in choices {
        let id = choice.id.clone();
        let mut line = ListRow::new(format!("graph-pick-{}", choice.id), choice.name.clone())
            .selected(held == Some(choice.id.as_str()))
            .size_class(size);
        if !choice.about.is_empty() {
            line = line.subtitle(choice.about.clone());
        }
        if let Some(n) = choice.count {
            line = line.meta(count(locale, usize::try_from(n).unwrap_or(usize::MAX)));
        }
        list = list.child(
            line.on_press(move |state: &mut S| send(state, make(RowRef(id.clone()))))
                .build(t),
        );
    }
    list
}

fn active<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (kinds, topics): (&[Choice], &[Choice]),
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    let locale = page.locale;
    let panel = &page.subjects;
    let mut chips = Vec::new();
    if let (Some(id), Some(name)) = (panel.kind.as_ref(), named(kinds, panel.kind.as_deref())) {
        let off = BrainIntent::GraphKind(RowRef(id.clone()));
        chips.push(
            Chip::new(
                "graph-active-kind",
                M::PickedKind.say(locale, &[("name", name)]),
            )
            .size(ChipSize::Sm)
            .glyph(&glyphs::CLOSE)
            .selected(true)
            .size_class(size)
            .on_press(move |state: &mut S| send(state, off.clone()))
            .build(t)
            .min_h(touch_target(t, size)),
        );
    }
    if let (Some(id), Some(name)) = (panel.topic.as_ref(), named(topics, panel.topic.as_deref())) {
        let off = BrainIntent::GraphTopic(RowRef(id.clone()));
        chips.push(
            Chip::new(
                "graph-active-topic",
                M::PickedTopic.say(locale, &[("name", name)]),
            )
            .size(ChipSize::Sm)
            .glyph(&glyphs::CLOSE)
            .selected(true)
            .size_class(size)
            .on_press(move |state: &mut S| send(state, off.clone()))
            .build(t)
            .min_h(touch_target(t, size)),
        );
    }
    if chips.is_empty() {
        return None;
    }
    Some(
        row()
            .key("graph-filters")
            .role("group")
            .label(M::ActiveFilters.text(locale))
            .w_full()
            .gap(t.layout.space.xs)
            .flex_wrap()
            .center_y()
            .child(typography::meta(t, size, M::ActiveFilters.text(locale)))
            .children(chips),
    )
}

pub(super) fn bar<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> El {
    let send = host.send;
    let edit = &page.find;
    let field = TextFieldProps::new(GRAPH_FIND_KEY, M::GraphFind.text(locale))
        .labelless()
        .placeholder(M::GraphFindHint.text(locale))
        .view_with(t, edit, host.find, |input| {
            input.on_submit(move |state: &mut S, _| send(state, BrainIntent::GraphFind))
        })
        .min_h(touch_target(t, size))
        .grow(1.0)
        .min_w(t.layout.space.none)
        .max_w(t.layout.sidebar_width * FIND_SHARE);
    let kinds = kind_choices(page);
    let topics = topic_choices(page);
    let picking = page.subjects.picking;
    let kind_words = named(&kinds, page.subjects.kind.as_deref()).map_or_else(
        || M::KindPick.text(locale).to_owned(),
        |name| M::PickedKind.say(locale, &[("name", name)]),
    );
    let topic_words = named(&topics, page.subjects.topic.as_deref()).map_or_else(
        || M::TopicPick.text(locale).to_owned(),
        |name| M::PickedTopic.say(locale, &[("name", name)]),
    );
    let depth = switch(
        t,
        ("graph-depth", M::Depth),
        (
            &DEPTHS,
            vec![
                M::DepthOne.text(locale).to_owned(),
                M::DepthTwo.text(locale).to_owned(),
            ],
            page.subjects.depth,
        ),
        locale,
        (send, BrainIntent::GraphDepth),
    );
    let layout = switch(
        t,
        ("graph-layout", M::Layout),
        (
            &LAYOUTS,
            vec![
                M::Clustered.text(locale).to_owned(),
                M::Radial.text(locale).to_owned(),
            ],
            page.subjects.layout,
        ),
        locale,
        (send, BrainIntent::GraphLayout),
    );
    let mut controls = row()
        .key("graph-bar")
        .w_full()
        .gap(t.layout.space.sm)
        .flex_wrap()
        .center_y()
        .child(field);
    if !kinds.is_empty() {
        controls = controls.child(opener(
            t,
            ("graph-kind-pick", kind_words),
            (GraphPicker::Kind, picking == Some(GraphPicker::Kind)),
            size,
            send,
        ));
    }
    if !topics.is_empty() {
        controls = controls.child(opener(
            t,
            ("graph-topic-pick", topic_words),
            (GraphPicker::Topic, picking == Some(GraphPicker::Topic)),
            size,
            send,
        ));
    }
    controls = controls.child(depth).child(layout).child(small(
        t,
        ("graph-fit", M::Fit.text(locale), ButtonKind::Ghost),
        (false, false),
        size,
        (send, BrainIntent::GraphFit),
    ));
    let mut area = col()
        .key("graph-bar-area")
        .w_full()
        .gap(t.layout.space.xs)
        .child(controls);
    match picking {
        Some(GraphPicker::Kind) if !kinds.is_empty() => {
            area = area.child(picker(t, page, (GraphPicker::Kind, &kinds), size, send));
        },
        Some(GraphPicker::Topic) if !topics.is_empty() => {
            area = area.child(picker(t, page, (GraphPicker::Topic, &topics), size, send));
        },
        _ => {},
    }
    area.children(active(t, page, (&kinds, &topics), size, send))
}
