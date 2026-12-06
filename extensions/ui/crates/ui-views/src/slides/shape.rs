//! One shape drawn at its frame: its text, or its kind's name where the
//! replica holds no text; on the stage, selected with its move grip, its
//! resize corner and its delete button, its text open in the kit's field,
//! the arrows nudging it, and who else is in it.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::{AreaDraft, TextAreaProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Drag, El, Key, KeyEvent, Phase, col, el};
use systemprompt_ui_components::{focus, typography};

use super::geometry::{DeckFrame, DeckScale, FrameHandle, next_frame};
use super::model::{DeckShape, DeckShapeKind};
use super::words::{SlidesWords as W, one};
use super::{SlideOp, SlidesHost, SlidesIntent, dispatch, send, typed};
use crate::transcript::RowRef;

pub(super) const fn kind_word(kind: &DeckShapeKind) -> Option<W> {
    match kind {
        DeckShapeKind::Image => Some(W::Image),
        DeckShapeKind::Table => Some(W::Table),
        DeckShapeKind::Other(_) => Some(W::Embedded),
        DeckShapeKind::Rectangle => Some(W::Rectangle),
        DeckShapeKind::Ellipse => Some(W::Ellipse),
        DeckShapeKind::Line => Some(W::Line),
        DeckShapeKind::Title | DeckShapeKind::Body | DeckShapeKind::Text => None,
    }
}

// Why: the box at its frame, its outline drawn for the kinds that are one.
pub(super) fn placed(
    t: &Tokens,
    key: String,
    kind: &DeckShapeKind,
    frame: DeckFrame,
    scale: DeckScale,
) -> El {
    let l = &t.layout;
    let at = col()
        .key(key)
        .absolute(scale.points(frame.x), scale.points(frame.y))
        .w(scale.points(frame.w))
        .h(scale.points(frame.h))
        .clip_rounded(l.radius_none);
    match kind {
        DeckShapeKind::Rectangle => at.fill(t.colors.accent_subtle),
        DeckShapeKind::Ellipse => at.fill(t.colors.accent_subtle).radius(l.radius_full),
        DeckShapeKind::Line => at
            .center_y()
            .child(el().w_full().h(l.hairline).fill(t.colors.text_disabled)),
        _ => at,
    }
}

// Why: what the shape reads as, without any way to change it: a thumbnail
// at caption size, a presented slide at reading size.
pub(super) fn words(
    t: &Tokens,
    shape: &DeckShape,
    (size, locale): (SizeClass, Locale),
    small: bool,
) -> El {
    if shape.kind.locked() {
        let name = kind_word(&shape.kind).map_or("", |w| w.text(locale));
        return typography::caption(t, size, name);
    }
    let mut lines = col().w_full().gap(t.layout.space.xxs);
    for p in &shape.paragraphs {
        let line = match (small, shape.kind.is_title()) {
            (true, _) => typography::caption(t, size, p.text.clone()),
            (false, true) => typography::section_title(t, size, p.text.clone()),
            (false, false) => typography::body(t, size, p.text.clone()),
        };
        lines = lines.child(line.wrap());
    }
    lines
}

// Why: what the stage knows when it draws one shape.
#[derive(Debug, Clone)]
pub(super) struct ShapeAt {
    pub scale: DeckScale,
    pub size: SizeClass,
    pub locale: Locale,
    pub editable: bool,
    pub selected: bool,
    pub editing: bool,
    pub frame: DeckFrame,
    pub guides: Vec<DeckFrame>,
    pub peers: Vec<String>,
}

pub(super) fn on_stage<S: SlidesHost>(
    t: &Tokens,
    shape: &DeckShape,
    at: &ShapeAt,
    text: &systemprompt_ui_components::theme::rune::TextEdit,
) -> El {
    let id = shape.id.as_str().to_owned();
    let name = kind_word(&shape.kind).map_or_else(
        || W::ShapeText.text(at.locale).to_owned(),
        |w| w.text(at.locale).to_owned(),
    );
    let mut el = placed(t, format!("shape-{id}"), &shape.kind, at.frame, at.scale)
        .role("group")
        .label(name);
    if at.selected {
        el = el.border(focus::width(t), focus::color(t));
    }
    let body = if at.editing {
        TextAreaProps::new(format!("shape-{id}-text"), W::ShapeText.text(at.locale))
            .bare()
            .view_with(
                t,
                &t.kit,
                AreaDraft::new(text, |s: &mut S| s.slides().state.text_mut()),
                |area| {
                    area.on_change(|s: &mut S, _| typed(s))
                        .on_key(|s: &mut S, ev: &KeyEvent, _| {
                            let out = ev.key == Key::Escape;
                            if out {
                                dispatch(s, &SlidesIntent::ClearSelection);
                            }
                            out
                        })
                },
            )
            .autofocus()
    } else {
        words(t, shape, (at.size, at.locale), false)
    };
    el = el.child(body);
    if at.editable && !at.editing {
        el = pressable::<S>(el, RowRef(id), at.selected && at.editable);
    }
    for (n, peer) in at.peers.iter().enumerate() {
        el = el.child(
            typography::caption(t, at.size, one(W::Peer, at.locale, ("name", peer)))
                .key(format!("slide-peer-{}-{n}", shape.id)),
        );
    }
    if at.selected && at.editable && !at.editing {
        el = grips::<S>(t, el, shape, at);
    }
    el
}

fn pressable<S: SlidesHost>(el: El, row: RowRef, edit_on_press: bool) -> El {
    let keyed = row.clone();
    el.focusable(true)
        .on_press(move |s: &mut S| {
            dispatch(s, &SlidesIntent::SelectShape(row.clone()));
            if edit_on_press {
                dispatch(s, &SlidesIntent::EditText);
            }
        })
        .on_key(move |s: &mut S, ev: &KeyEvent, _| {
            let intent = match ev.key {
                Key::Enter => SlidesIntent::EditText,
                Key::Delete | Key::Backspace => SlidesIntent::DeleteShape,
                Key::Escape => SlidesIntent::ClearSelection,
                _ => return false,
            };
            dispatch(s, &SlidesIntent::SelectShape(keyed.clone()));
            dispatch(s, &intent);
            true
        })
}

fn grips<S: SlidesHost>(t: &Tokens, el: El, shape: &DeckShape, at: &ShapeAt) -> El {
    let s = &t.layout.space;
    let (w, h) = (at.scale.points(at.frame.w), at.scale.points(at.frame.h));
    let id = shape.id.as_str();
    let mover = grip::<S>(t, shape, at, FrameHandle::Move)
        .key(format!("shape-{id}-move"))
        .label(W::MoveGrip.text(at.locale))
        .absolute(s.none, s.none)
        .w(w)
        .h(s.sm);
    let corner = grip::<S>(t, shape, at, FrameHandle::Resize)
        .key(format!("shape-{id}-resize"))
        .label(W::ResizeGrip.text(at.locale))
        .absolute((w - s.sm).max(s.none), (h - s.sm).max(s.none))
        .w(s.sm)
        .h(s.sm);
    let target = RowRef(id.to_owned());
    let remove = ButtonProps::new(format!("shape-{id}-remove"), W::RemoveShape.text(at.locale))
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |st: &mut S| {
            dispatch(st, &SlidesIntent::SelectShape(target.clone()));
            dispatch(st, &SlidesIntent::DeleteShape);
        });
    el.child(mover).child(corner).child(remove)
}

fn grip<S: SlidesHost>(t: &Tokens, shape: &DeckShape, at: &ShapeAt, handle: FrameHandle) -> El {
    let (id, start, scale, guides) = (shape.id.clone(), at.frame, at.scale, at.guides.clone());
    let tolerance = scale.units(t.layout.space.sm);
    let steps = (
        scale.units(t.layout.space.xxs).max(1),
        scale.units(t.layout.space.md).max(1),
    );
    let keyed = id.clone();
    el().role("button")
        .description(W::GripKeys.text(at.locale))
        .fill(focus::color(t))
        .radius(t.layout.radius_full)
        .focusable(true)
        .on_drag(move |s: &mut S, d: &mut Drag, _| {
            let travel = (scale.units(d.dx), scale.units(d.dy));
            let state = s.slides().state;
            match d.phase {
                Phase::Down => state.grab(id.clone(), handle, start),
                Phase::Move => state.follow(travel, &guides, tolerance),
                Phase::Up => {
                    state.follow(travel, &guides, tolerance);
                    let op = state.release(d.cancelled());
                    send(s, op);
                },
            }
        })
        .on_key(move |s: &mut S, ev: &KeyEvent, _| {
            let step = if ev.mods.shift { steps.1 } else { steps.0 };
            let (dx, dy) = match ev.key {
                Key::Left => (-step, 0),
                Key::Right => (step, 0),
                Key::Up => (0, -step),
                Key::Down => (0, step),
                _ => return false,
            };
            let frame = next_frame(start, handle, dx, dy);
            send(
                s,
                (frame != start).then(|| SlideOp::SetFrame {
                    shape: keyed.clone(),
                    frame,
                }),
            );
            true
        })
}
