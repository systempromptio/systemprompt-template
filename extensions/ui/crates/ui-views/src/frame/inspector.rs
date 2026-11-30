//! The details panel in its three presentations: a third pane that opens by
//! its width and narrows the main column at Wide, the kit's trailing drawer
//! at Regular, and a pushed page at Compact, which a back button, Escape,
//! the system Back key or a drag from the leading edge sends back. It is
//! drawn only around content the caller has; there is no empty panel.

use systemprompt_ui_components::drawer::{Drawer, DrawerSide, DrawerState};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    Drag, El, Key, KeyEvent, Phase, SwipeEdge, Transition, Tx, col, row, text,
};
use systemprompt_ui_components::typography::TextRole;

use super::drawer::DrawerAccess;
use super::sidebar::open_width;
use super::titlebar::{control_size, sized};
use super::{Dispatch, FrameIntent, SizeClass, hit_target, strings};

// Why: the share of the page a back drag must cross before it commits, as
// the platform's own back gesture does.
const BACK_SHARE: f32 = 0.33;

// Why: the details panel shows subjects (paths, commands, rules) whole, so
// it is about nine tall rows wide (360 pt on both brands) rather than the
// sidebar's width.
const INSPECTOR_IN_ROWS: f32 = 9.0;

fn inspector_width(t: &Tokens) -> f32 {
    (t.layout.row_tall * INSPECTOR_IN_ROWS).max(open_width(t))
}

pub(super) fn pane(t: &Tokens, content: Option<El>) -> El {
    let s = &t.layout.space;
    let w = inspector_width(t);
    let open = content.is_some();
    let slot = col()
        .key("inspector")
        .role("complementary")
        .label(strings::DETAILS)
        .expanded(open)
        .h_full()
        .w(if open { w } else { s.none })
        .motion(t.motion.panel)
        .clip_soft(s.none);
    let Some(content) = content else {
        return slot.a11y_hidden();
    };
    let k = &t.kit;
    let surface = col()
        .key("inspector-surface")
        .fill(k.c.surface_raised)
        .radius(k.radius.md)
        .border(t.layout.hairline, k.c.border_muted)
        .clip_soft(s.none)
        .child(content)
        .w(w - s.xs)
        .grow(1.0);
    slot.pr(s.xs)
        .pb(s.xs)
        .child(systemprompt_ui_components::motion::still(surface))
}

// Why: at Regular the panel is the kit's trailing drawer over the main
// column, bound to its own state in the host's.
pub(super) fn floating<S: 'static>(
    t: &Tokens,
    content: Option<El>,
    state: &DrawerState,
    access: DrawerAccess<S>,
    reduced: bool,
) -> Vec<El> {
    let mut layer = Vec::new();
    let mut drawer = Drawer::new("inspector", strings::DETAILS)
        .side(DrawerSide::Trailing)
        .bind(access)
        .opener("toggle-inspector")
        .width(inspector_width(t))
        .reduced_motion(reduced);
    if let Some(content) = content {
        drawer = drawer.child(overlay_bar(t, access)).child(content);
    }
    drawer.build(t, state, &mut layer);
    layer
}

// Why: the overlay is modal, so it opens with focus on its own close
// button; Escape or a press there closes it, and the kit's drawer hands
// focus back to the details toggle that opened it.
fn overlay_bar<S: 'static>(t: &Tokens, access: DrawerAccess<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let size = SizeClass::Regular;
    let close = IconButtonProps::new(
        "inspector-close",
        &systemprompt_ui_components::theme::rune_kit::glyphs::CLOSE,
        strings::HIDE_DETAILS,
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(size))
    .view(t, move |state: &mut S| access(state).close());
    row()
        .key("inspector-bar")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(
            text(strings::DETAILS)
                .key("inspector-title")
                .role("heading")
                .level(2)
                .font(TextRole::SectionTitle.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .truncate(),
        )
        .child(sized(close, t, size).autofocus())
}

// Why: a pushed page is the one place a compact frame leads with a way
// back, and it arrives as the platform's own push does (section 4 of the
// native bar leaves the phone's navigation motion to the panel token). It holds focus while it shows (the page under it is inert), its
// back button takes focus on open, and Escape, the system Back key and a
// drag from the leading edge all return to the conversation.
pub(super) fn pushed<S: 'static>(t: &Tokens, content: El, width: f32, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    let spring = t.motion.panel;
    systemprompt_ui_components::motion::moving(col())
        .key("inspector")
        .role("complementary")
        .label(strings::DETAILS)
        .pin(Some(s.none), Some(s.none), Some(s.none), Some(s.none))
        .fill(t.kit.c.surface_raised)
        .transition(Transition::offset(width, s.none))
        .transition_motion(spring, spring)
        .modal(false, move |state: &mut S| {
            send(state, FrameIntent::ToggleInspector)
        })
        .on_key(move |state: &mut S, ev: &KeyEvent, _: &mut Tx| {
            if ev.key == Key::BrowserBack {
                send(state, FrameIntent::ToggleInspector);
                return true;
            }
            false
        })
        .child(systemprompt_ui_components::motion::still(back_bar(t, send)))
        .child(systemprompt_ui_components::motion::still(content))
        .on_edge_drag(
            SwipeEdge::Left,
            s.lg,
            move |state: &mut S, drag: &mut Drag, tx: &mut Tx| {
                if drag.phase == Phase::Up && !drag.cancelled() && drag.dx > width * BACK_SHARE {
                    tx.animated();
                    send(state, FrameIntent::ToggleInspector);
                }
            },
        )
}

fn back_bar<S: 'static>(t: &Tokens, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let size = SizeClass::Compact;
    let back = IconButtonProps::new(
        "inspector-back",
        &glyphs::CHEVRON_LEFT,
        strings::BACK_TO_SESSION,
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(size))
    .view(t, move |state: &mut S| {
        send(state, FrameIntent::ToggleInspector)
    });
    row()
        .key("inspector-bar")
        .w_full()
        .min_h(t.layout.row_tall.max(hit_target(t, size)))
        .px(s.xs)
        .gap(s.xs)
        .center_y()
        .border_sides(
            [s.none, s.none, t.layout.hairline, s.none],
            k.c.border_muted,
        )
        .child(sized(back, t, size).autofocus())
        .child(
            text(strings::DETAILS)
                .key("inspector-title")
                .role("heading")
                .level(1)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .truncate(),
        )
}
