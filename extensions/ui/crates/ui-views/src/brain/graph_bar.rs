//! The row above the graph: find a subject, how far to look, the arrangement,
//! fit, and the kinds and topics to narrow it to.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::graph::{FocusDepth, LayoutKind};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::cards::small;
use super::model::BrainPage;
use super::strings::MoreWords as M;
use super::{BrainHost, BrainIntent, Dispatch};
use crate::drive::touch_target;
use crate::transcript::RowRef;

pub(super) const GRAPH_FIND_KEY: &str = "graph-find";
const FIND_SHARE: f32 = 1.5;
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

fn chip<S: 'static>(
    t: &Tokens,
    (key, label, on): (String, String, bool),
    size: SizeClass,
    (send, intent): (Dispatch<S>, BrainIntent),
) -> El {
    Chip::new(key, label)
        .size(ChipSize::Sm)
        .selected(on)
        .size_class(size)
        .on_press(move |state: &mut S| send(state, intent.clone()))
        .build(t)
        .min_h(touch_target(t, size))
}

fn narrowing<S: 'static>(t: &Tokens, page: &BrainPage, size: SizeClass, send: Dispatch<S>) -> El {
    let panel = &page.subjects;
    let kinds = page.kind_list.iter().map(|k| {
        chip(
            t,
            (
                format!("graph-kind-{}", k.id),
                k.name.clone(),
                panel.kind.as_deref() == Some(k.id.as_str()),
            ),
            size,
            (send, BrainIntent::GraphKind(RowRef(k.id.clone()))),
        )
    });
    let topics = page.topics.iter().map(|topic| {
        chip(
            t,
            (
                format!("graph-topic-{}", topic.id),
                topic.name.clone(),
                panel.topic.as_deref() == Some(topic.id.as_str()),
            ),
            size,
            (send, BrainIntent::GraphTopic(RowRef(topic.id.clone()))),
        )
    });
    row()
        .key("graph-filters")
        .role("group")
        .label(M::GraphFilters.text(page.locale))
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(kinds.chain(topics))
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
        .w_full()
        .max_w(t.layout.sidebar_width * FIND_SHARE);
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
    let fit = small(
        t,
        ("graph-fit", M::Fit.text(locale), ButtonKind::Ghost),
        (false, false),
        size,
        (send, BrainIntent::GraphFit),
    );
    let controls = row()
        .key("graph-bar")
        .w_full()
        .gap(t.layout.space.sm)
        .flex_wrap()
        .child(depth)
        .child(layout)
        .child(fit);
    col()
        .key("graph-bar-area")
        .w_full()
        .gap(t.layout.space.xs)
        .child(field)
        .child(controls)
        .child(narrowing(t, page, size, send))
}
