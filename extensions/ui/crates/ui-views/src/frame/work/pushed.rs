//! The working pane at Compact: a pushed page over the conversation, which
//! a back button, Escape or the system Back key sends back. It is drawn only
//! around a pane the caller has; there is no empty page.

use crate::frame::work::strings::WorkWords;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::motion::still;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, Tx, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::titlebar::{control_size, sized};
use super::super::{SizeClass, hit_target};
use super::{WorkDispatch, WorkIntent};

// Why: a pushed page is the one place a compact frame leads with a way
// back. The phone host supplies no navigation motion, so the page changes
// at once. It holds focus while it shows (the page under it is inert), its
// back button takes focus on open, and Escape and the system Back key
// return to the conversation by asking the host to hide the pane.
pub(in super::super) fn pushed<S: 'static>(
    t: &Tokens,
    pane: El,
    send: WorkDispatch<S>,
    locale: Locale,
) -> El {
    let s = &t.layout.space;
    still(col())
        .key("pane-page")
        .role("complementary")
        .label(WorkWords::WorkPane.text(locale))
        .pin(Some(s.none), Some(s.none), Some(s.none), Some(s.none))
        .fill(t.kit.c.surface_raised)
        .modal(false, move |state: &mut S| {
            send(state, WorkIntent::TogglePane);
        })
        .on_key(move |state: &mut S, ev: &KeyEvent, _: &mut Tx| {
            if ev.key == Key::BrowserBack {
                send(state, WorkIntent::TogglePane);
                return true;
            }
            false
        })
        .child(back_bar(t, send, locale))
        .child(pane)
}

fn back_bar<S: 'static>(t: &Tokens, send: WorkDispatch<S>, locale: Locale) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let size = SizeClass::Compact;
    let label = WorkWords::BackToConversation.text(locale);
    let back = IconButtonProps::new("pane-back", &glyphs::CHEVRON_LEFT, label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| send(state, WorkIntent::TogglePane));
    row()
        .key("pane-page-bar")
        .w_full()
        .min_h(size.bar_height(t).max(hit_target(t, size)))
        .px(s.xs)
        .gap(s.xs)
        .center_y()
        .border_sides(
            [s.none, s.none, t.layout.hairline, s.none],
            k.c.border_muted,
        )
        .child(sized(back, t, size).autofocus())
        .child(
            text(WorkWords::WorkPane.text(locale))
                .key("pane-page-title")
                .role("heading")
                .level(1)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .truncate(),
        )
}
