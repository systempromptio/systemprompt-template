//! The working pane floating over the conversation where it cannot dock: a
//! modal panel at the trailing edge with a scrim that closes it.

use crate::frame::work::strings::WorkWords;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::motion::{self, moving, still};
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Transition, col, el};

use super::toggles::TOGGLE_PANE;
use super::{WorkDispatch, WorkIntent};

pub(super) fn overlay<S: 'static>(
    t: &Tokens,
    width: f32,
    pane: El,
    (reduced, send): (bool, WorkDispatch<S>),
    locale: Locale,
) -> Vec<El> {
    let k = &t.kit;
    let s = &t.layout.space;
    let curve = motion::panel(t, reduced);
    let scrim = el()
        .key("pane-scrim")
        .absolute(s.none, s.none)
        .w_full()
        .h_full()
        .fill(k.c.scrim)
        .a11y_hidden();
    let panel = col()
        .key("column-pane")
        .role("dialog")
        .label(WorkWords::WorkPane.text(locale))
        .w(width)
        .h_full()
        .pin(None, Some(s.none), Some(s.none), Some(s.none))
        .fill(surface::fill(t, Elevation::Overlay))
        .border_sides([s.none, s.none, s.none, t.layout.hairline], k.c.border_base)
        .modal(true, move |st: &mut S| send(st, WorkIntent::TogglePane))
        .focus_return(TOGGLE_PANE)
        .child(still(pane));
    let panel = moving(k.elevate(panel, &k.elevation.overlay))
        .transition(Transition::offset(width, s.none).combined(Transition::opacity()))
        .transition_motion(curve, curve);
    vec![motion::overlay(t, scrim), panel]
}
