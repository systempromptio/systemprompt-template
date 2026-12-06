//! The graph bar's own controls: the find field and the depth and layout
//! switches.

use systemprompt_ui_components::graph::{FocusDepth, LayoutKind};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::graph_bar::GRAPH_FIND_KEY;
use super::model::BrainPage;
use super::strings::MoreWords as M;
use super::{BrainHost, BrainIntent, Dispatch};
use crate::drive::touch_target;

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

pub(super) fn find_field<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> El {
    let send = host.send;
    TextFieldProps::new(GRAPH_FIND_KEY, M::GraphFind.text(locale))
        .labelless()
        .placeholder(M::GraphFindHint.text(locale))
        .view_with(t, &page.find, host.find, |input| {
            input.on_submit(move |state: &mut S, _| send(state, BrainIntent::GraphFind))
        })
        .min_h(touch_target(t, size))
        .grow(1.0)
        .min_w(t.layout.space.none)
        .max_w(t.layout.sidebar_width * FIND_SHARE)
}

pub(super) fn switches<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    locale: Locale,
    send: Dispatch<S>,
) -> [El; 2] {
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
    [depth, layout]
}
