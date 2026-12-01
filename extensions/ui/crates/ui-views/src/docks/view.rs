//! Where the docks sit: the head request on an Acrylic surface floating over
//! the reading column, pinned right above the composer and out of its flow
//! (so the transcript never jumps), over a soft scrim rising from the
//! composer, fading in when it arrives;
//! the requests behind it listed under a count. At Compact the dock is a
//! bottom sheet, edge to edge above the composer and so above the keyboard,
//! with a grabber: a drag down or Escape lowers it to one line that raises
//! it again. Nothing else in the dock moves.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation, Material, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, KeyEvent, LiveRegion, Tx, col, el, row};
use systemprompt_ui_components::typography;

use super::approval::approval_widget;
use super::keys::on_key;
use super::question::question_dock;
use super::queue::{queue, title};
use super::{DockHost, DockIntent, DockRequest, DockState, strings};
use crate::pickers::sheet;
use crate::transcript::{CardFrame, approval_card_in};

pub const DOCK_KEY: &str = "dock";
// Why: the element the host focuses (`Tx::focus_when_shown`) when a request
// arrives, so the card's keys answer it with no pointer.
pub const DOCK_FOCUS: &str = "dock-region";
// Why: about the height of an approval dock, in the theme's tall rows: the
// travel the stack's spring and the sheet's drag are measured over.
const TRAVEL_ROWS: f32 = 8.0;
// Why: the frame's phone gutter (at least 16 pt, frame/window.rs), which a
// Compact sheet spans out over to reach the screen's edges.
const PHONE_GUTTER: f32 = 16.0;

// Why: how far the scrim rises above the composer, as a share of the
// dock's travel, and how much of the page colour it holds at its foot.
const SCRIM_SHARE: f32 = 1.5;
const SCRIM_OPACITY: f32 = 0.9;

fn travel(t: &Tokens) -> f32 {
    t.layout.row_tall * TRAVEL_ROWS
}

fn announce(request: &DockRequest) -> String {
    match request {
        DockRequest::Approval(_) => strings::announce_approval(&title(request)),
        DockRequest::Question(_) => strings::announce_question(&title(request)),
    }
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

// Why: the lowered sheet: the grabber and one line naming what waits, with
// Show to raise it; the request is still answerable once raised.
fn lowered<S: 'static>(t: &Tokens, head: &DockRequest, size: SizeClass, host: DockHost<S>) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let line = row()
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(
            typography::body_strong(t, size, announce(head))
                .key("dock-lowered-title")
                .truncate()
                .grow(1.0)
                .shrink()
                .min_w(s.none),
        )
        .child(
            ButtonProps::new("dock-show", strings::SHOW)
                .kind(ButtonKind::Secondary)
                .view(t, move |state: &mut S| send(state, DockIntent::Expand))
                .min_h(crate::frame::hit_target(t, size))
                .label(strings::UNHIDE),
        );
    let bar = col()
        .key(format!("dock-lowered-{}", head.call()))
        .w_full()
        .px(s.md)
        .pb(s.sm)
        .fill(surface::fill(t, Elevation::Overlay))
        .child(grabber(t, size, host))
        .child(line);
    surface::shape(t, bar, Elevation::Overlay, Notch::Large)
}

fn head_card<S: 'static>(
    t: &Tokens,
    state: &DockState,
    size: SizeClass,
    host: DockHost<S>,
    offline: bool,
) -> Option<El> {
    let head = state.head()?;
    let s = &t.layout.space;
    // Why: the head's group names and announces the request; it holds the
    // sheet's grabber and the offline line, and is the card's first line.
    let mut lead = col()
        .key(format!("dock-head-{}", head.call()))
        .role("group")
        .label(announce(head))
        .live_region(LiveRegion::Assertive)
        .w_full()
        .gap(s.xs);
    if size.is_compact() {
        lead = lead.child(grabber(t, size, host));
    }
    let mut held = size.is_compact();
    if let Some(words) = strings::heading(state.waiting()) {
        held = true;
        lead = lead.child(typography::meta(t, size, words).key("dock-queue-count"));
    }
    if offline {
        held = true;
        lead = lead.child(
            InlineNotice::new("dock-offline", strings::OFFLINE)
                .size_class(size)
                .build(t),
        );
    }
    // Why: a lead with nothing in it is no line at all, so it takes no gap.
    let top: Vec<El> = held.then_some(lead).into_iter().collect();
    let announced = !top.is_empty();
    let queued = (state.waiting() > 0).then(|| queue(t, state, size, host));
    // Why: an approval's dock IS its card, whole (one frame, one
    // structure); a question keeps the dock's own surface.
    // Why: at Regular and Wide every request floats on the one Acrylic surface.
    let compact = size.is_compact();
    let card = match head {
        DockRequest::Approval(a) if !compact => {
            approval_widget(t, a, size, host, (top, queued.into_iter().collect()))
        },
        DockRequest::Approval(a) => {
            // Why: the phone's card is the one raised surface on the ground,
            // with no shadow and the control radius.
            let frame = CardFrame {
                elevation: Elevation::Raised,
                notch: Notch::Small,
                top,
                foot: queued.into_iter().collect(),
                widen: true,
            };
            approval_card_in(t, a, size, host.card, frame)
        },
        DockRequest::Question(q) => {
            let inner = col()
                .w_full()
                .gap(s.sm)
                .padding(if compact { s.md } else { s.lg })
                .pt(if compact { s.none } else { s.md })
                .children(top)
                .child(question_dock(t, q, size, host))
                .children(queued);
            return Some(if compact {
                surface::shape(
                    t,
                    inner.fill(surface::fill(t, Elevation::Overlay)),
                    Elevation::Overlay,
                    Notch::Large,
                )
            } else {
                surface::material(t, inner, Material::Dialog)
            });
        },
    };
    // Why: with no lead line the request itself announces the arrival.
    Some(if announced {
        card
    } else {
        card.live_region(LiveRegion::Assertive)
    })
}

// Why: the docks above the composer, or nothing when nothing waits.
// `offline` keeps the request answerable and says the answer waits for the
// connection; the frame's one connection strip says the rest.
pub fn dock<S: 'static>(
    t: &Tokens,
    state: &DockState,
    size: SizeClass,
    host: DockHost<S>,
    offline: bool,
) -> Option<El> {
    let head = state.head()?;
    let s = &t.layout.space;
    let compact = size.is_compact();
    let body = if compact && state.is_lowered() {
        lowered(t, head, size, host)
    } else {
        // Why: only the card's frame moves (the sheet's edge at Compact, the
        // fade on arrival); what the card holds lands at once inside it.
        let card = head_card(t, state, size, host, offline)?;
        let card = col()
            .key("dock-card")
            .w_full()
            .child(systemprompt_ui_components::motion::still(card));
        let card = if compact {
            systemprompt_ui_components::motion::moving(sheet::follow(
                t,
                card,
                &state.sheet,
                travel(t),
            ))
        } else {
            card
        };
        if state.is_arrival(head.call()) && !state.is_returning(head.call()) {
            // Why: an arriving request enters as a dialog and glows its
            // edge once (S3).
            systemprompt_ui_components::motion::dialog(
                t,
                systemprompt_ui_components::effects::arrival(t, card),
            )
        } else {
            card
        }
    };
    let root = col()
        .key(DOCK_FOCUS)
        .role("region")
        .label(strings::DOCK)
        .focusable(true)
        .w_full()
        .on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| on_key(host, size, state, ev, tx))
        .child(body);
    // Why: the frame owns the reading measure and the dock sits in its
    // composer slot; at Compact the sheet reaches out over the gutter to
    // the screen's edges, and at Regular and Wide it floats above it.
    Some(if compact {
        col()
            .key(DOCK_KEY)
            .pt(s.xs)
            .child(root)
            .mx(-s.md.max(PHONE_GUTTER))
    } else {
        float(t, root)
    })
}

// Why: a zero-height mark in the composer slot's flow that the dock and
// its scrim hang up from, so a request arriving or leaving moves nothing:
// the transcript keeps its place and only the widget fades over it. The
// scrim is a soft rise of the page colour, dimming only the lines under
// the widget; the conversation stays readable and still.
fn float(t: &Tokens, root: El) -> El {
    let s = &t.layout.space;
    let page = t.kit.c.bg_base;
    let scrim = el()
        .key("dock-scrim")
        .pin(Some(s.none), None, Some(s.none), Some(s.none))
        .h(travel(t) * SCRIM_SHARE)
        .linear_gradient(
            s.none,
            [
                (s.none, t.kit.alpha(page, SCRIM_OPACITY)),
                (1.0, t.kit.alpha(page, s.none)),
            ],
        )
        .a11y_hidden();
    let slot = col()
        .key(DOCK_KEY)
        .pin(Some(s.none), None, Some(s.none), Some(s.xs))
        .child(root);
    el().key("dock-float")
        .w_full()
        .h(s.none)
        .child(scrim)
        .child(slot)
}

// Why: the composer slot holds the dock and the composer together, so the
// dock shares the reading column's edges; at Regular and Wide the dock is
// a zero-height mark whose widget floats above the composer.
#[must_use]
pub fn with_composer(dock: Option<El>, composer: El) -> El {
    col()
        .key("dock-stack")
        .w_full()
        .children(dock)
        .child(composer)
}
