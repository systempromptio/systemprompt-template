//! The section page at Compact: a header with Back and the section's title,
//! the section below. It replaces the list at once, and a swipe from the
//! leading edge goes back, returning focus to the row.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Drag, El, Phase, SwipeEdge, Tx, col, row};
use systemprompt_ui_components::{glyphs as kit_glyphs, typography};

use super::page::{SECTION_HEADING, body, row_key};
use super::strings::{Words, look};
use super::{SettingsExtras, SettingsHost, SettingsIntent, SettingsModel, SettingsSection};
use crate::governance::touch_height;

// Why: a swipe back counts once the finger has crossed a third of the page.
const BACK_SHARE: f32 = 0.33;

// Why: a page's title is set as a page title at every size; pushed at
// Compact it is the screen's first heading, beside the sidebar's Settings
// at Regular and Wide it is the second.
pub(super) fn heading(
    t: &Tokens,
    (section, l): (SettingsSection, Locale),
    size: SizeClass,
    focusable: bool,
) -> El {
    let words = look::section(l, section);
    let level = if size.is_compact() { 1 } else { 2 };
    let styled = typography::page_title(t, size, words);
    styled
        .key(SECTION_HEADING)
        .role("heading")
        .label(words)
        .level(level)
        .focusable(focusable)
        .truncate()
}

pub(super) fn pushed<S: 'static>(
    t: &Tokens,
    section: SettingsSection,
    model: &SettingsModel<'_>,
    host: SettingsHost<S>,
    extras: &SettingsExtras<'_, S>,
) -> El {
    let s = &t.layout.space;
    let size = SizeClass::Compact;
    let l = extras.locale;
    let send = host.send;
    let back_to = row_key(section);
    let hit = touch_height(t, size);
    let back_row = back_to.clone();
    // Why: Back returns focus to the row the person came from, so the press
    // needs the transaction; the button's own handler is replaced by it.
    let back = IconButtonProps::new(
        "settings-back",
        &kit_glyphs::CHEVRON_LEFT,
        Words::Back.text(l),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, |_: &mut S| {})
    .on_press_tx(move |st: &mut S, tx: &mut Tx| {
        send(st, SettingsIntent::Back);
        tx.focus_when_shown(back_row.clone(), true);
    });
    let back = size.hold(t, back);
    let header = row()
        .key("settings-page-header")
        .w_full()
        .min_h(hit)
        .gap(s.xs)
        .center_y()
        .border_sides([s.none, s.none, hairline(t), s.none], t.kit.c.border_muted)
        .child(back)
        .child(heading(t, (section, l), size, true));
    col()
        .key(format!("settings-page-{}", section.id()))
        .w_full()
        .h_full()
        .fill(t.kit.c.layer_01)
        .child(header)
        .child(
            col()
                .w_full()
                .px(s.md)
                .py(s.md)
                .gap(s.md)
                .child(
                    typography::meta(t, size, look::about_section(l, section))
                        .key(super::layout::DESCRIPTION_KEY)
                        .w_full()
                        .wrap(),
                )
                .child(body(t, (section, model), size, host, extras)),
        )
        .on_edge_drag(
            SwipeEdge::Left,
            s.lg,
            move |st: &mut S, drag: &mut Drag, tx: &mut Tx| {
                if drag.phase == Phase::Up && drag.dx > drag.w * BACK_SHARE {
                    send(st, SettingsIntent::Back);
                    tx.focus_when_shown(back_to.clone(), true);
                }
            },
        )
}
