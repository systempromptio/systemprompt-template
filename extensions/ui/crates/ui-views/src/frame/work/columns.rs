//! The Regular and Wide body row: the sidebar, the conversation and the
//! working pane side by side as the [`Fit`] places them. A docked side sits
//! beside the conversation behind a divider that resizes it: a drag follows
//! the pointer and settles on the panel spring when let go, the arrow keys
//! step it, Home and a double press put it back to its default width, and a
//! drag under half its minimum collapses it. Only a release, a key or a
//! reader's set value raises an intent, once. A pane that cannot dock floats
//! over the conversation as a modal with a scrim that closes it. A hidden or
//! closed side draws nothing and takes no focus.

use crate::frame::work::strings::WorkWords;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::motion::{moving, still};
use systemprompt_ui_components::pointer;
use systemprompt_ui_components::split::{GripEnd, WidthGrip};
use systemprompt_ui_components::surface::{self, Material};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    Drag, El, Key, KeyEvent, Phase, Spring, Transition, col, el, row,
};

use super::super::sidebar::open_width;
use super::toggles::{resize, toggle};
use super::{
    CHAT_MIN, Fit, HAIRLINE, PANE_MIN, SIDEBAR_MAX, SIDEBAR_MIN, Shown, Side, WorkDispatch,
    WorkIntent, pane_max,
};

pub const PANE_DEFAULT: f32 = 440.0;
pub const STEP: f32 = 8.0;
pub const BIG_STEP: f32 = 40.0;

/// How the columns reach the host's drag state.
pub type ColumnAccess<S> = fn(&mut S) -> &mut ColumnDrag;

/// A divider held by the pointer: which side, and the kit's [`WidthGrip`]
/// following the drag.
///
/// The host keeps one in its state so the column follows the pointer between
/// frames; the side's width stays the host's, changed only by the intent the
/// release raises.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ColumnDrag {
    held: Option<(Side, WidthGrip)>,
}

impl ColumnDrag {
    #[must_use]
    pub const fn is_held(&self) -> bool {
        self.held.is_some()
    }

    #[must_use]
    pub fn width(&self, side: Side) -> Option<f32> {
        self.held
            .filter(|(held, _)| *held == side)
            .map(|(_, grip)| grip.shown_width())
    }

    fn follow(&mut self, travel: f32) {
        if let Some((_, grip)) = &mut self.held {
            grip.follow(travel);
        }
    }

    fn release(&mut self, side: Side) -> Option<WorkIntent> {
        match self.held.take()?.1.end() {
            GripEnd::Unchanged => None,
            GripEnd::Width(width) => Some(resize(side, width)),
            GripEnd::Collapsed => Some(toggle(side)),
        }
    }
}

/// What the columns draw from: the fit, the host's drag,
/// `Cx::is_reduced_motion` and the language the dividers are named in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Columns {
    pub fit: Fit,
    pub drag: ColumnDrag,
    pub reduced: bool,
    pub locale: Locale,
}

/// How the columns reach the host: `send` takes every intent, `drag`
/// reaches the [`ColumnDrag`] in the host's state.
#[derive(Debug)]
pub struct ColumnEvents<S> {
    pub send: WorkDispatch<S>,
    pub drag: ColumnAccess<S>,
}

impl<S> Clone for ColumnEvents<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ColumnEvents<S> {}

#[derive(Clone, Copy)]
struct Range {
    min: f32,
    max: f32,
    default: f32,
}

impl Range {
    const fn clamp(self, width: f32) -> f32 {
        width.round().clamp(self.min, self.max)
    }
}

#[must_use]
pub const fn sidebar_default(t: &Tokens) -> f32 {
    open_width(t).clamp(SIDEBAR_MIN, SIDEBAR_MAX)
}

fn range(t: &Tokens, side: Side, fit: &Fit, window: f32) -> Range {
    let (min, max, default, other) = match side {
        Side::Sidebar => (SIDEBAR_MIN, SIDEBAR_MAX, sidebar_default(t), fit.pane),
        Side::Pane => (PANE_MIN, pane_max(window), PANE_DEFAULT, fit.sidebar),
    };
    let room = window - CHAT_MIN - other.taken() - HAIRLINE;
    let max = max.min(room).max(min);
    Range {
        min,
        max,
        default: default.clamp(min, max),
    }
}

fn column(t: &Tokens, key: &'static str, width: f32, motion: Spring, content: El) -> El {
    col()
        .key(key)
        .w(width)
        .h_full()
        .clip_soft(t.layout.space.none)
        .token_motion(motion)
        .transition(Transition::none())
        .child(still(content))
}

#[must_use]
pub fn columns<S: 'static>(
    t: &Tokens,
    c: &Columns,
    [sidebar, chat, pane]: [El; 3],
    events: ColumnEvents<S>,
) -> El {
    let s = &t.layout.space;
    let fit = &c.fit;
    let ColumnEvents { send, drag } = events;
    let window = fit.chat + fit.sidebar.taken() + fit.pane.taken();
    let motion = if c.drag.is_held() || c.reduced {
        Spring::NONE
    } else {
        t.motion.panel
    };
    let grip = s.xs.max(HAIRLINE);
    let slot = |side: Side, at: Shown, key: &'static str, content: El| match at {
        Shown::Docked(width) => {
            let now = c.drag.width(side).unwrap_or(width);
            let r = range(t, side, fit, window);
            let wide = (now + HAIRLINE - grip).max(s.none);
            Some((
                column(t, key, wide, motion, content),
                divider(
                    t,
                    (side, width, c.drag.width(side).is_some()),
                    r,
                    (send, drag),
                    c.locale,
                ),
            ))
        },
        Shown::Overlay(_) | Shown::Hidden | Shown::Closed => None,
    };
    let chat = col()
        .key("column-chat")
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .h_full()
        .token_motion(motion)
        .child(still(chat));
    let mut body = moving(row())
        .key("frame-columns")
        .w_full()
        .grow(1.0)
        .min_h(s.none);
    if let Some((column, divider)) = slot(Side::Sidebar, fit.sidebar, "column-sidebar", sidebar) {
        body = body.child(column).child(divider);
    }
    body = body.child(chat);
    if let Shown::Overlay(width) = fit.pane {
        return body.children(super::overlay::overlay(
            t,
            width,
            pane,
            (c.reduced, send),
            c.locale,
        ));
    }
    if let Some((column, divider)) = slot(Side::Pane, fit.pane, "column-pane", pane) {
        body = body.child(divider).child(column);
    }
    body
}

// Why: the divider arrives with its column and lands at once; only the
// column's width moves (N1). At rest it is one subtle hairline: the band
// wears its side's ground, so no gutter strip or second edge shows. Hovered
// it tints, pressed it takes the selection, held or focused from the
// keyboard its hairline is focus ink; no ring is drawn over the pane.
fn grip(t: &Tokens, side: Side, key: &'static str, holding: bool) -> El {
    let k = &t.kit;
    let ink = if holding {
        k.c.border_focus
    } else {
        k.c.border_muted
    };
    let line = still(
        el().w(HAIRLINE)
            .h_full()
            .fill(ink)
            .focus_fill(k.c.border_focus)
            .a11y_hidden(),
    );
    let grip = still(row().key(key)).h_full().center_y();
    let grip = match side {
        Side::Sidebar => surface::material(t, grip.justify_end(), Material::Chrome),
        Side::Pane => surface::content(t, grip.center()),
    };
    let grip = if holding {
        grip.fill(t.colors.interaction_selected)
    } else {
        grip
    };
    grip.child(line)
}

fn divider<S: 'static>(
    t: &Tokens,
    (side, width, holding): (Side, f32, bool),
    r: Range,
    (send, access): (WorkDispatch<S>, ColumnAccess<S>),
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (key, label, sign) = match side {
        Side::Sidebar => (
            "divider-sidebar",
            WorkWords::ResizeSidebar.text(locale),
            1.0,
        ),
        Side::Pane => ("divider-pane", WorkWords::ResizePane.text(locale), -1.0),
    };
    grip(t, side, key, holding)
        .role("separator")
        .label(label)
        .range_value(f64::from(width), f64::from(r.min), f64::from(r.max))
        .range_step(f64::from(STEP))
        .w(s.xs.max(HAIRLINE))
        .cursor(pointer::RESIZE_COLUMN)
        .focusable(true)
        .hover_fill(k.c.hover)
        .press_fill(t.colors.interaction_selected)
        .no_focus_ring()
        .on_drag(move |st: &mut S, d: &mut Drag, _| {
            let held = access(st);
            match d.phase {
                Phase::Down => {
                    let grip = WidthGrip::press(width, r.min, r.max, r.default);
                    held.held = Some((side, grip));
                },
                Phase::Move => held.follow(d.dx * sign),
                Phase::Up => {
                    held.follow(d.dx * sign);
                    let committed = held.release(side);
                    let intent = if d.cancelled() {
                        None
                    } else if d.clicks >= 2 {
                        Some(resize(side, r.default))
                    } else {
                        committed
                    };
                    if let Some(intent) = intent {
                        send(st, intent);
                    }
                },
            }
        })
        .on_key(move |st: &mut S, ev: &KeyEvent, _| {
            let step = if ev.mods.shift { BIG_STEP } else { STEP };
            let to = match ev.key {
                Key::Left => f32::mul_add(step, -sign, width),
                Key::Right => f32::mul_add(step, sign, width),
                Key::Home => r.default,
                _ => return false,
            };
            send(st, resize(side, r.clamp(to)));
            true
        })
        .on_set_value(move |st: &mut S, value, _| send(st, resize(side, r.clamp(value as f32))))
}
