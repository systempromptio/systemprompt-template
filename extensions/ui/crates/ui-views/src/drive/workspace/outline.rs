//! The document's outline: its headings to three levels from the top one,
//! indented by level, the one the caret or the reader is in marked current,
//! each a press that scrolls the page to its block (and, while editing, puts
//! the caret there). One rail for the read body and the live editor; where
//! the rail, the page and the drawer do not fit, the rail gives way first
//! and opens from the bar's toggle as a flyout instead.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::flyout::{Flyout, Placement};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, Tx, col, row};
use systemprompt_ui_components::typography;

use super::model::WorkspaceDocument;
use super::outline_layout::{divider, outline_width};
use super::words::{WorkspaceWords as W, one};
use super::{Report, Send, WorkspaceIntent};
use crate::drive::{PREVIEW_MEASURE, touch_target};
use crate::look;

pub(super) const OUTLINE_KEY: &str = "workspace-outline";
const TOGGLE_KEY: &str = "workspace-outline-toggle";

// Why: the outline shows three levels under the document's top one;
// deeper headings sit at the third.
const DEPTH: u8 = 3;

// Why: the rail's width, and the drawer's beside the page, in body-text
// ems; with the page's measure they say whether all three fit.
const RAIL_EMS: f32 = 15.0;
const DRAWER_EMS: f32 = 22.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Rail {
    Off,
    Beside,
    Over,
}

// Why: whether the rail, the page and the drawer beside it all fit.
#[must_use]
pub fn fits(t: &Tokens, (width, drawer): (f32, bool)) -> bool {
    let em = t.kit.ty.ui.size;
    let side = if drawer { em * DRAWER_EMS } else { 0.0 };
    width >= em.mul_add(RAIL_EMS, PREVIEW_MEASURE) + side
}

// Why: with room the rail shows while it is wanted; without, the outline
// shows only once the bar's toggle opened it, so it never covers the page
// unasked.
pub(super) fn place(t: &Tokens, doc: &WorkspaceDocument, room: (f32, bool)) -> Rail {
    if doc.outline.is_empty() {
        return Rail::Off;
    }
    match (fits(t, room), doc.panes.outline, doc.panes.over) {
        (true, true, _) => Rail::Beside,
        (false, _, true) => Rail::Over,
        _ => Rail::Off,
    }
}

fn items<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    (send, over): (Send<S>, bool),
) -> El {
    let s = &t.layout.space;
    let top = doc.outline.iter().map(|h| h.level).min().unwrap_or(1);
    let items = doc.outline.iter().enumerate().map(|(n, h)| {
        let depth = (h.level.saturating_sub(top) + 1).min(DEPTH);
        let current = doc.reading == Some(n);
        let kind = if current {
            ButtonKind::Secondary
        } else {
            ButtonKind::Ghost
        };
        let id = h.id.clone();
        let target = doc.blocks.get(h.paragraph).cloned();
        let focus = doc.focus.clone();
        let button = ButtonProps::new(format!("outline-item-{n}"), h.text.clone())
            .kind(kind)
            .size(ButtonSize::Small)
            .truncate()
            .view_tx(t, move |state: &mut S, tx: &mut Tx| {
                send(state, WorkspaceIntent::GoToHeading(id.clone()));
                if let Some(part) = &target {
                    tx.scroll_into_view(part.clone());
                }
                if let Some(field) = &focus {
                    tx.focus(field.clone(), false);
                }
                if over {
                    send(state, WorkspaceIntent::CloseOutline);
                }
            })
            .min_h(look::control_height(t, size).max(touch_target(t, size)));
        let button = if current {
            button.label(one(W::OutlineCurrent, doc.locale, ("heading", &h.text)))
        } else {
            button
        };
        row()
            .role("listitem")
            .w_full()
            .pl(s.sm * f32::from(depth - 1))
            .child(button)
    });
    col()
        .role("list")
        .label(W::Outline.text(doc.locale))
        .w_full()
        .gap(s.xxs)
        .children(items)
}

pub(super) fn rail<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    (send, report): (Send<S>, Report<S>),
) -> El {
    let s = &t.layout.space;
    let rail = col()
        .key(OUTLINE_KEY)
        .role("navigation")
        .label(W::Outline.text(doc.locale))
        .w(outline_width(t, doc.panes.outline_width))
        .h_full()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .px(s.sm)
        .gap(s.xxs)
        .child(
            typography::item_title(t, size, W::Outline.text(doc.locale))
                .role("heading")
                .level(2),
        )
        .child(items(t, doc, size, (send, false)));
    row()
        .key("workspace-outline-rail")
        .h_full()
        .min_h(s.none)
        .child(rail)
        .child(divider(t, doc, report))
}

pub(super) fn over<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    send: Send<S>,
    layer: &mut Vec<El>,
) {
    let words = W::Outline.text(doc.locale);
    Flyout::new(OUTLINE_KEY, TOGGLE_KEY, words)
        .title(words)
        .placement(Placement::BottomStart)
        .size_class(size)
        .child(items(t, doc, size, (send, true)))
        .on_close(move |state: &mut S| send(state, WorkspaceIntent::CloseOutline))
        .build(t, layer);
}
