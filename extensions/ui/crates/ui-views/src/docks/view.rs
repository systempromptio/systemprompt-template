//! The composer's place: the composer, or the request held there, never
//! both. A held request stands in the kit's dock frame on the composer's
//! own surface, in the reading column's flow where the composer was, so
//! the transcript above it never moves under a scrim. At Compact the frame
//! is a bottom sheet, edge to edge and so above the keyboard, with a
//! grabber: a drag down or Escape lowers it to one line that raises it
//! again. A notice or a review lowers at any size to one line over the
//! composer, so the person keeps writing while it waits.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::dock_frame::{DockFrame, FrameActionKind, FrameExpand};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, KeyEvent, LiveRegion, Tx, col, row};
use systemprompt_ui_components::{motion, typography};

use super::bindings::EXPAND_KEYS;
use super::frame::{act, held};
use super::keys::on_key;
use super::queue::{announce, queue, title};
use super::strings::{self, DockWords as W};
use super::{ComposerSlot, DockHost, DockIntent, DockRequest, DockState, composer_slot, notice};
use crate::pickers::sheet;
use systemprompt_ui_components::locale::{Catalogue, Locale};

pub const DOCK_KEY: &str = "dock";
// Why: the element the host focuses (`Tx::focus_when_shown`) when a request
// arrives, so the frame's keys answer it with no pointer.
pub const DOCK_FOCUS: &str = "dock-region";
// Why: about the height of an approval frame, in the theme's tall rows:
// the travel the sheet's drag is measured over.
const TRAVEL_ROWS: f32 = 8.0;
// Why: the body's cap before it scrolls, in tall rows: a little under half
// of a laptop's reading pane, so the conversation keeps the larger share.
const CAP_ROWS: f32 = 7.0;
// Why: on a phone the request is a sheet with its actions stacked under
// the body, so the body's cap is shorter, yet tall enough that an ordinary
// approval (what asks, its pattern, the rule) is read whole with no
// scroll and no Show more: at four rows its last line was cut in half.
const CAP_ROWS_COMPACT: f32 = 5.0;
// Why: the frame's phone gutter (at least 16 pt, frame/window.rs), which a
// Compact sheet spans out over to reach the screen's edges.
const PHONE_GUTTER: f32 = 16.0;

fn travel(t: &Tokens) -> f32 {
    t.layout.row_tall * TRAVEL_ROWS
}

// Why: a notice or a review lowered keeps the composer under one line;
// anything else lowered is the Compact sheet's grabber line alone.
pub(super) const fn lowers_to_strip(head: &DockRequest) -> bool {
    matches!(head, DockRequest::Notice(_) | DockRequest::Review(_))
}

fn grabber<S: 'static>(t: &Tokens, size: SizeClass, host: DockHost<S>) -> El {
    sheet::draggable(
        sheet::grabber(t, "dock-grabber", size),
        host.state,
        |d: &mut DockState| &mut d.sheet,
        travel(t),
        |_: &mut S, _, _: &mut Tx| {},
    )
}

fn show<S: 'static>(t: &Tokens, (l, size): (Locale, SizeClass), host: DockHost<S>) -> El {
    let send = host.send;
    ButtonProps::new("dock-show", W::Show.text(l))
        .kind(ButtonKind::Secondary)
        .view(t, move |state: &mut S| send(state, DockIntent::Expand))
        .min_h(crate::frame::hit_target(t, size))
        .label(W::Unhide.text(l))
}

fn lowered_line(t: &Tokens, l: Locale, head: &DockRequest, size: SizeClass) -> El {
    let words = match head {
        DockRequest::Notice(n) => notice::lowered_words(l, n),
        other => announce(l, other),
    };
    typography::body_strong(t, size, words)
        .key("dock-lowered-title")
        .truncate()
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
}

// Why: the lowered sheet: the grabber and one line naming what waits, with
// Show to raise it; the request is still answerable once raised.
fn lowered<S: 'static>(
    (t, l): (&Tokens, Locale),
    head: &DockRequest,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let s = &t.layout.space;
    let line = row()
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(lowered_line(t, l, head, size))
        .child(show(t, (l, size), host));
    let bar = col()
        .key(format!("dock-lowered-{}", head.id()))
        .w_full()
        .px(s.md)
        .pb(s.sm)
        .fill(surface::fill(t, Elevation::Overlay))
        .child(grabber(t, size, host))
        .child(line);
    surface::shape(t, bar, Elevation::Overlay, Notch::Large)
}

// Why: a lowered notice or review is one quiet line over the composer,
// with Show to raise it again.
fn strip<S: 'static>(
    (t, l): (&Tokens, Locale),
    head: &DockRequest,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let s = &t.layout.space;
    row()
        .key(format!("dock-strip-{}", head.id()))
        .role("status")
        .label(title(l, head))
        .w_full()
        .px(s.md)
        .gap(s.sm)
        .center_y()
        .child(lowered_line(t, l, head, size))
        .child(show(t, (l, size), host))
}

fn framed<S: 'static>(
    t: &Tokens,
    state: &DockState,
    (head, at, of): (&DockRequest, usize, usize),
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let l = state.locale;
    let parts = held(t, state, head, size, host);
    let expanded = state.is_expanded();
    let toggle = act(
        "dock-expand",
        if expanded {
            W::Collapse.text(l)
        } else {
            W::Expand.text(l)
        },
        FrameActionKind::Quiet,
        host,
        DockIntent::ToggleExpand,
    )
    .name(W::ToggleExpand.text(l))
    .keys(EXPAND_KEYS);
    let mut frame = DockFrame::new(format!("dock-held-{}", head.id()), parts.title)
        .announce(
            strings::announce_place(l, &announce(l, head), at + 1, of),
            LiveRegion::Assertive,
        )
        .children(parts.body)
        .actions(parts.actions)
        .hints(parts.hints)
        .expand(FrameExpand { expanded, toggle })
        .size_class(size)
        .busy(parts.busy)
        .arrival(state.is_arrival(head.id()));
    if !parts.uncapped {
        let rows = match (size.is_compact(), of > 1) {
            (true, true) => CAP_ROWS_COMPACT - 1.0,
            (true, false) => CAP_ROWS_COMPACT,
            (false, _) => CAP_ROWS,
        };
        frame = frame.cap(t.layout.row_tall * rows);
    }
    if let Some(lead) = parts.lead {
        frame = frame.lead(lead);
    }
    if let Some(q) = queue(l, (at, of), host) {
        frame = frame.queue(q);
    }
    if size.is_compact() {
        frame = frame.top(grabber(t, size, host));
        return motion::moving(sheet::follow(t, frame.build(t), &state.sheet, travel(t)));
    }
    frame.build(t)
}

fn region<S: 'static>((l, size): (Locale, SizeClass), host: DockHost<S>, body: El) -> El {
    col()
        .key(DOCK_FOCUS)
        .role("region")
        .label(W::Dock.text(l))
        .focusable(true)
        .w_full()
        .on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| on_key(host, size, state, ev, tx))
        .child(body)
}

// Why: the one view of the composer's place every host draws: the composer
// when nothing is held, otherwise the held request in its place (a lowered
// notice or review keeps the composer under its one line).
pub fn slot_view<S: 'static>(
    t: &Tokens,
    state: &DockState,
    size: SizeClass,
    host: DockHost<S>,
    composer: El,
) -> El {
    let ComposerSlot::Held { head, at, of } = composer_slot(state) else {
        return composer;
    };
    let s = &t.layout.space;
    let l = state.locale;
    if state.is_lowered() && lowers_to_strip(head) {
        return col()
            .key(DOCK_KEY)
            .w_full()
            .gap(s.xs)
            .child(region((l, size), host, strip((t, l), head, size, host)))
            .child(composer);
    }
    let compact = size.is_compact();
    let body = if compact && state.is_lowered() {
        lowered((t, l), head, size, host)
    } else {
        framed(t, state, (head, at, of), size, host)
    };
    let root = region((l, size), host, body);
    if compact {
        col()
            .key(DOCK_KEY)
            .pt(s.xs)
            .child(root)
            .mx(-s.md.max(PHONE_GUTTER))
    } else {
        col().key(DOCK_KEY).w_full().child(root)
    }
}
