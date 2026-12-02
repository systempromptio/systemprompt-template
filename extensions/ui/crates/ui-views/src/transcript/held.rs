//! The quiet line a call waiting on the person's decision carries in the
//! conversation. The request itself stands in the composer's place; this
//! line only says the call waits there, and a press (or Enter on it) asks
//! the host to bring the request forward and focus it.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::strings::TranscriptWords as W;
use super::{Dispatch, RowRef, TranscriptIntent};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::look;

// Why: one line in the meta role, polite, so arriving it is read once and
// never interrupts; it is a target of its own so the keyboard reaches the
// request from where the call is.
pub(super) fn waiting<S: 'static>(
    t: &Tokens,
    (l, call): (Locale, &str),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let target = RowRef(call.to_owned());
    let line = row()
        .key(format!("held-marker-{call}"))
        .role("button")
        .label(W::WaitingDecision.text(l))
        .description(W::GoToRequest.text(l))
        .live_region(LiveRegion::Polite)
        .w_full()
        .min_h(look::hit(t, size))
        .px(s.sm)
        .gap(s.xs)
        .center_y()
        .radius(k.radius.sm)
        .hover_fill(k.c.hover)
        .child(
            icon(&glyphs::CARET_RIGHT, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            text(W::WaitingDecision.text(l))
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .a11y_hidden(),
        );
    // Why: a focused line takes Return as its press (Space already is),
    // which asks for the request it waits on.
    k.interactive(line.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, TranscriptIntent::FocusHeld(target.clone())))
        .press_on_return()
}
