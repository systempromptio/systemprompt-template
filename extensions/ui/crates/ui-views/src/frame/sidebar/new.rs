//! New session, the sidebar's first row: the plus glyph and its label at
//! the rows' height and inset, with no fill or edge at rest; a hover is the
//! kit's one-frame colour change. Its keys are in its tooltip, never inside it.

use crate::frame::strings::FrameWords;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::super::{Dispatch, FrameIntent, SizeClass, row_height, tip};
use super::leaf_inset;
use crate::composer::INPUT_KEY;

pub(super) fn new_session<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    send: Dispatch<S>,
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    // Why: one filled accent action per screen, and that is the composer's
    // Send: New session is a row like the sessions under it, its glyph on
    // the session titles' edge.
    let item = row()
        .key("new-session")
        .role("button")
        .label(FrameWords::NewSession.text(locale))
        .w_full()
        .min_h(row_height(t, size))
        .pl(leaf_inset(t) - s.xs)
        .pr(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .child(
            icon(&glyphs::PLUS, t.icons.md)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            text(FrameWords::NewSession.text(locale))
                .key("label")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    let item = k
        .interactive(item.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::NewSession);
            // Why: a new session is for typing in; its composer takes focus.
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        });
    row()
        .key("new-session-row")
        .w_full()
        .px(s.xs)
        .pt(s.xs)
        .child(tip(
            item,
            FrameWords::NewSession.text(locale),
            &FrameIntent::NewSession,
        ))
}
