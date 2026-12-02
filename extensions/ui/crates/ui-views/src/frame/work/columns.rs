//! The Regular and Wide body row: the sidebar, the conversation and the
//! working pane side by side as the [`Fit`] places them. A docked side sits
//! beside the conversation behind a divider that resizes it: a drag follows
//! the pointer and settles on the panel spring when let go, the arrow keys
//! step it, Home and a double press put it back to its default width, and a
//! drag under half its minimum collapses it. Only a release, a key or a
//! reader's set value raises an intent, once. A pane that cannot dock floats
//! over the conversation as a modal with a scrim that closes it. A hidden or
//! closed side draws nothing and takes no focus.

use systemprompt_ui_components::motion::{self, moving, still};
use systemprompt_ui_components::pointer;
use systemprompt_ui_components::split::{GripEnd, WidthGrip};
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    Drag, El, Key, KeyEvent, Phase, Spring, Transition, col, el, row,
};

use super::super::sidebar::open_width;
use super::toggles::{TOGGLE_PANE, resize, toggle};
use super::{
    CHAT_MIN, Fit, HAIRLINE, PANE_MIN, SIDEBAR_MAX, SIDEBAR_MIN, Shown, Side, WorkDispatch,
    WorkIntent, pane_max, strings,
};

// Why: the pane's width until dragged: a document's measure beside the chat.
pub const PANE_DEFAULT: f32 = 440.0;
// Why: an arrow key moves a divider one grid step, Shift five.
pub const STEP: f32 = 8.0;
pub const BIG_STEP: f32 = 40.0;

/// How the columns reach the host's drag state.
pub type ColumnAccess<S> = fn(&mut S) -> &mut ColumnDrag;

/// A divider held by the pointer: which side, and the kit's [`WidthGrip`]
/// following the drag. The host keeps one in its state so the column
/// follows the pointer between frames; the side's width stays the host's,
/// changed only by the intent the release raises.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ColumnDrag {
    held: Option<(Side, WidthGrip)>,
}

impl ColumnDrag {
    #[must_use]
    pub const fn is_held(&self) -> bool {
        self.held.is_some()
    }

    // Why: the width a held side shows, 0 while the drag has collapsed it.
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

/// What the columns draw from: the fit, the host's drag, and
/// `Cx::is_reduced_motion`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Columns {
    pub fit: Fit,
    pub drag: ColumnDrag,
    pub reduced: bool,
}

/// How the columns reach the host: `send` takes every intent, `drag`
/// reaches the [`ColumnDrag`] in the host's state.
pub struct ColumnEvents<S> {
    pub send: WorkDispatch<S>,
    pub drag: ColumnAccess<S>,
}

#[derive(Clone, Copy)]
struct Range {
    min: f32,
    max: f32,
    default: f32,
}

impl Range {
    fn clamp(self, width: f32) -> f32 {
        width.round().clamp(self.min, self.max)
    }
}

// Why: the sidebar's default is the theme's sidebar width, in its range.
#[must_use]
pub fn sidebar_default(t: &Tokens) -> f32 {
    open_width(t).clamp(SIDEBAR_MIN, SIDEBAR_MAX)
}

// Why: a side's range is fit.rs's, capped so a drag never takes the
// conversation under its minimum beside the other side as shown.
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

// Why: a docked side's width moves on the panel spring, at once while its
// divider is held or under reduced motion; it never fades in or out.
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
    // Why: the divider is wider than fit.rs's hairline; the side gives up the
    // difference so the conversation keeps exactly the fit's width.
    let grip = s.xs.max(HAIRLINE);
    let slot = |side: Side, at: Shown, key: &'static str, content: El| match at {
        Shown::Docked(width) => {
            let now = c.drag.width(side).unwrap_or(width);
            let r = range(t, side, fit, window);
            let wide = (now + HAIRLINE - grip).max(s.none);
            Some((
                column(t, key, wide, motion, content),
                divider(t, (side, width), r, send, drag),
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
        return body.children(overlay(t, width, pane, c.reduced, send));
    }
    if let Some((column, divider)) = slot(Side::Pane, fit.pane, "column-pane", pane) {
        body = body.child(divider).child(column);
    }
    body
}

// Why: a strip the extra-small space step wide around the hairline, tinted
// on hover and focus. A drag away from the conversation widens the side.
fn divider<S: 'static>(
    t: &Tokens,
    (side, width): (Side, f32),
    r: Range,
    send: WorkDispatch<S>,
    access: ColumnAccess<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (key, label, sign) = match side {
        Side::Sidebar => ("divider-sidebar", strings::RESIZE_SIDEBAR, 1.0),
        Side::Pane => ("divider-pane", strings::RESIZE_PANE, -1.0),
    };
    // Why: the divider arrives with its column and lands at once; only the
    // column's width moves (N1).
    let line = still(
        el().w(HAIRLINE)
            .h_full()
            .fill(k.c.border_base)
            .a11y_hidden(),
    );
    still(el().key(key))
        .role("separator")
        .label(label)
        .range_value(f64::from(width), f64::from(r.min), f64::from(r.max))
        .range_step(f64::from(STEP))
        .w(s.xs.max(HAIRLINE))
        .h_full()
        .center()
        .cursor(pointer::RESIZE_COLUMN)
        .focusable(true)
        .focus_fill(t.colors.selection)
        .focus_ring(HAIRLINE * 2.0, -HAIRLINE, k.c.border_focus)
        .hover(t.colors.selection)
        .child(line)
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
                Key::Left => width - step * sign,
                Key::Right => width + step * sign,
                Key::Home => r.default,
                _ => return false,
            };
            send(st, resize(side, r.clamp(to)));
            true
        })
        .on_set_value(move |st: &mut S, value, _| send(st, resize(side, r.clamp(value as f32))))
}

// Why: the kit's drawer keeps its openness in a DrawerState, but the pane's
// is the host's: Escape and a scrim press raise TogglePane instead.
fn overlay<S: 'static>(
    t: &Tokens,
    width: f32,
    pane: El,
    reduced: bool,
    send: WorkDispatch<S>,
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
        .label(strings::WORK_PANE)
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
