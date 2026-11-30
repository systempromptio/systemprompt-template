//! The pushed section page at Compact: a header with Back and the section's
//! title (holding the matched id the list row gave up), the section below,
//! entering from the trailing edge on the overlay token and going back on
//! a swipe from the leading edge, which returns focus to the row.

use systemprompt_ui_components::glyphs as kit_glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    Drag, Edge, El, Phase, SwipeEdge, Transition, Tx, col, row, text,
};

use super::page::{SECTION_HEADING, body, row_key, section_match};
use super::{SettingsHost, SettingsIntent, SettingsModel, SettingsSection, strings};
use crate::governance::touch_height;

// Why: a swipe back counts once the finger has crossed a third of the page.
const BACK_SHARE: f32 = 0.33;

pub(super) fn heading(t: &Tokens, section: SettingsSection, matched: bool) -> El {
    let mut el = text(strings::section(section))
        .key(SECTION_HEADING)
        .role("heading")
        .level(1)
        .focusable(true)
        .font(t.headings.heading)
        .color(t.kit.c.text_base)
        .truncate();
    if matched {
        el = el
            .matched(section_match(section))
            .matched_motion(t.motion.morph);
    }
    el
}

pub(super) fn pushed<S: 'static>(
    t: &Tokens,
    section: SettingsSection,
    model: &SettingsModel<'_>,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let size = SizeClass::Compact;
    let send = host.send;
    let back_to = row_key(section);
    let hit = touch_height(t, size);
    let back = IconButtonProps::new("settings-back", &kit_glyphs::CHEVRON_LEFT, strings::BACK)
        .kind(IconButtonKind::Ghost)
        .view(t, move |st: &mut S| send(st, SettingsIntent::Back))
        .min_w(hit)
        .min_h(hit);
    let header = row()
        .key("settings-page-header")
        .w_full()
        .min_h(hit)
        .gap(s.xs)
        .center_y()
        .border_sides([s.none, s.none, hairline(t), s.none], t.kit.c.border_muted)
        .child(back)
        .child(heading(t, section, true));
    let travel = if model.reduced_motion {
        Transition::opacity()
    } else {
        Transition::push(Edge::Trailing)
    };
    let spring = t.motion.overlay;
    col()
        .key(format!("settings-page-{}", section.id()))
        .w_full()
        .h_full()
        .fill(t.kit.c.layer_01)
        .transition(travel)
        .token_motion(spring)
        .transition_motion(spring, spring)
        .child(header)
        .child(
            col()
                .w_full()
                .px(s.md)
                .py(s.md)
                .child(body(t, section, model, size, host)),
        )
        .on_edge_drag(
            SwipeEdge::Left,
            s.lg,
            move |st: &mut S, drag: &mut Drag, tx: &mut Tx| {
                if drag.phase == Phase::Up && drag.dx > drag.w * BACK_SHARE {
                    send(st, SettingsIntent::Back);
                    tx.animated();
                    tx.focus_when_shown(back_to.clone(), true);
                }
            },
        )
}
