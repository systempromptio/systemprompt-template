//! The open document where the working pane holds it, as the pane's width
//! lets it: a class read from the width the document actually has (not the
//! window's), one compact bar, the changes proposed to it over the page,
//! and the drawer a page over the editor in place of a column squeezing it.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, col, el};
use systemprompt_ui_views::drive::proposals;
use systemprompt_ui_views::drive::workspace::{WorkspaceDocument, WorkspaceParts};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::Shown;

use super::super::super::destinations::drive;
use super::super::super::{LiveApp, work};
use super::draw::{parts, share_trigger, sheet};

/// Where a document is drawn, and the width it has there.
#[derive(Debug, Clone, Copy)]
pub(super) enum Seat {
    Centre,
    Pane(f32),
}

impl Seat {
    pub(super) fn parts(self, app: &LiveApp, size: SizeClass) -> WorkspaceParts<'_> {
        let mut parts = parts(app, size);
        if let Self::Pane(width) = self {
            parts.width = width;
        }
        parts
    }

    // Why: in the centre the drawer is the pane's, and the bar's toggle says
    // whether the pane shows it; in the pane it is a page Info asks for.
    pub(super) fn settle(self, app: &LiveApp, doc: &mut WorkspaceDocument) {
        doc.panes.drawer = match self {
            Self::Centre => work::centre::side_shown(app),
            Self::Pane(_) => {
                let ws = &app.drive.ui.workspace;
                ws.info && ws.drawer.page().is_open()
            },
        };
        // Why: the pane is too narrow for the contents column, so the pane's
        // document is built without it rather than narrowed on every frame.
        if matches!(self, Self::Pane(_)) {
            doc.panes.outline = false;
        }
    }
}

// Why: the width the pane has, which the frame's fit settles; a window
// narrow enough to push the pane as a page gives it the whole width.
pub(super) fn pane_width(app: &LiveApp) -> f32 {
    let window = app.window.frame.width;
    match work::view::fitted(app, window).pane {
        Shown::Docked(width) | Shown::Overlay(width) => width,
        Shown::Hidden | Shown::Closed => window,
    }
}

// Why: the class a document lays itself out for follows its own width.
#[must_use]
pub(super) fn class_of(app: &LiveApp, window: SizeClass) -> (SizeClass, f32) {
    let width = pane_width(app);
    if window.is_compact() {
        (window, width)
    } else {
        (SizeClass::from_width(width), width)
    }
}

// Why: the Share popover anchors to its trigger, which the pane's overflow
// menu stands in for, so the trigger is mounted with no size of its own.
fn share(
    app: &LiveApp,
    t: &'static Tokens,
    at: (&DocumentId, &str),
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    el().key("work-document-share")
        .size(t.layout.space.none, t.layout.space.none)
        .clip_soft(t.layout.space.none)
        .a11y_hidden()
        .child(share_trigger(app, t, at, size, layer).focusable(false))
}

// Why: the open document with the changes waiting on it over its page.
#[must_use]
pub fn document_body(
    app: &LiveApp,
    t: &'static Tokens,
    (id, window): (&str, SizeClass),
    layer: &mut Vec<El>,
) -> El {
    let Ok(doc_id) = DocumentId::try_new(id.to_owned()) else {
        return col();
    };
    let name = app
        .drive
        .open
        .as_ref()
        .map(|o| o.name.clone())
        .unwrap_or_default();
    let (size, width) = class_of(app, window);
    let share = share(app, t, (&doc_id, &name), size, layer);
    let page = sheet(app, t, (&doc_id, &name), (size, Seat::Pane(width)), layer);
    let cards = app
        .work
        .proposals
        .get(id)
        .map_or(&[][..], |held| held.cards.as_slice());
    let mut body = col()
        .key("work-document")
        .w_full()
        .h_full()
        .gap(t.layout.space.sm)
        .child(share);
    if !cards.is_empty() {
        body = body.child(proposals(t, id, cards, (size, app.locale), drive::intent));
    }
    body.child(page)
}
