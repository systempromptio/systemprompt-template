//! The open live page's comments in its pane (dynwork `views/drive/marks.ts`,
//! `spot.ts` and the frame side of `viewer.tsx`): once the page has loaded,
//! and again whenever the threads or the marks toggle change, the marker runs
//! with the document's nodes and its open threads; a mark clicked opens its
//! thread, a pick on a numbered block opens the comment popup there, at that
//! node and where the pick sits in the window, and a press or Escape in the
//! page counts as one outside the popup. Only threads the host marked and
//! nodes it numbered are taken from the page, and a quote must be the node's.

use systemprompt_ui_screens::build::drive::AnchorChoice;
use systemprompt_ui_sections::drive::model::Access;
use systemprompt_ui_sections::drive::{DriveIntent as I, dispatch};
use systemprompt_ui_views::components::anchored_popover::Anchor;
use systemprompt_ui_views::drive::workspace::DocHeading;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::super::{LiveApp, work};
use super::super::super::port::anchors;
use super::super::workspace_marks;
use crate::platform::webview::driver::{PaneDriver, PaneHost};
use crate::platform::webview::marker::{MarkThread, jump, marker};
use crate::platform::webview::report::{PickRect, Report};

// Why: an anchor names a node bare or with the line's hash after a colon.
fn names(choice: &AnchorChoice, node: &str) -> bool {
    !choice.node.is_empty()
        && (choice.node == node
            || node
                .rsplit_once(':')
                .is_some_and(|(bare, _)| bare == choice.node))
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// Why: a page's script can change what it shows, never what the document
// holds; a node read cut short holds what follows its cut too.
#[must_use]
pub(super) fn holds(node: &str, quote: &str) -> bool {
    let wanted = squash(quote);
    let (body, cut) = node
        .strip_suffix('\u{2026}')
        .map_or((node, false), |b| (b, true));
    !wanted.is_empty() && (cut || squash(body).contains(&wanted))
}

#[must_use]
pub(super) fn threads(app: &LiveApp) -> Vec<MarkThread> {
    let list = anchors(app);
    app.drive
        .section
        .reader
        .as_ref()
        .and_then(|r| r.comments.as_ref())
        .map(|all| {
            all.iter()
                .filter(|c| !c.resolved && !c.reply)
                .filter_map(|c| {
                    let node = c.anchor.as_deref()?;
                    let block = list.iter().position(|a| names(a, node))?;
                    Some(MarkThread {
                        id: c.id.0.clone(),
                        block,
                        quote: None,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn script(app: &LiveApp) -> (String, Vec<String>) {
    let nodes: Vec<String> = anchors(app).iter().map(|a| a.excerpt.clone()).collect();
    let shown = app.drive.ui.workspace.panes.marks;
    let threads = if shown { threads(app) } else { Vec::new() };
    let ids = threads.iter().map(|t| t.id.clone()).collect();
    (marker(&nodes, &threads, shown), ids)
}

pub(super) fn mark<D: PaneDriver>(app: &mut LiveApp, host: &mut PaneHost<D>) {
    if !app.drive.ui.live.loaded {
        return;
    }
    let (said, ids) = script(app);
    let ui = &mut app.drive.ui;
    if ui.live.marked_with.as_deref() != Some(said.as_str()) {
        ui.live_slot.run(host, &said);
        ui.live.marks.retain(|m| ids.contains(&m.id));
        ui.live.marked = ids;
        ui.live.marked_with = Some(said);
    }
    if let Some(to) = ui.live.jump.take() {
        ui.live_slot.run(host, &to);
    }
}

// Why: the open live page goes to a heading of its index in its pane, the
// same occurrence of its text; answers whether the pane holds the page.
pub(crate) fn go_to(app: &mut LiveApp, outline: &[DocHeading], at: usize) -> bool {
    let open = app.drive.open.as_ref().map(|o| &o.id);
    let d = &mut app.drive.ui.live;
    if open.is_none() || open != d.document.as_ref() || d.source.is_none() {
        return false;
    }
    let Some(heading) = outline.get(at) else {
        return false;
    };
    let text = squash(&heading.text);
    let nth = outline
        .iter()
        .take(at)
        .filter(|h| squash(&h.text) == text)
        .count();
    d.jump = Some(jump(&text, nth, at));
    true
}

fn may_comment(app: &LiveApp) -> bool {
    app.drive
        .section
        .reader
        .as_ref()
        .and_then(|r| r.opened.as_ref())
        .is_some_and(|o| o.access >= Access::Comment)
}

fn written(app: &LiveApp) -> bool {
    let ui = &app.drive.ui.workspace;
    !ui.popup.draft().trim().is_empty() || !ui.note.text.trim().is_empty()
}

// Why: the pick's rectangle is in the frame's visible area; the window's is
// that moved to where the pane sits, cut to it, and none outside it.
#[must_use]
pub(super) fn placed(place: [f32; 4], rect: PickRect) -> Option<Anchor> {
    let left = (place[0] + rect.left as f32).max(place[0]);
    let top = (place[1] + rect.top as f32).max(place[1]);
    let right = (place[0] + (rect.left + rect.width) as f32).min(place[0] + place[2]);
    let bottom = (place[1] + (rect.top + rect.height) as f32).min(place[1] + place[3]);
    (right >= left && bottom >= top).then(|| Anchor {
        x: left,
        y: top,
        w: right - left,
        h: bottom - top,
    })
}

fn pick(app: &mut LiveApp, block: i64, quote: Option<&str>, rect: PickRect) {
    if !app.drive.ui.workspace.panes.marks || !may_comment(app) || written(app) {
        return;
    }
    let Some(index) = usize::try_from(block).ok() else {
        return;
    };
    let Some(node) = anchors(app).get(index).cloned() else {
        return;
    };
    if quote.is_some_and(|q| !holds(&node.excerpt, q)) {
        return;
    }
    let Some(at) = app.drive.ui.live.place.and_then(|p| placed(p, rect)) else {
        return;
    };
    dispatch(app, I::CommentOn(Some(node.node.clone())));
    let ui = &mut app.drive.ui.workspace;
    ui.comment_on = Some(index);
    ui.comment_node = Some(node.node);
    ui.popup_thread = None;
    ui.popup.offer(at);
}

pub(super) fn heard(app: &mut LiveApp, seen: Report) {
    match seen {
        Report::Mark { id } if app.drive.ui.live.marked.contains(&id) => {
            let centred = work::centre::document(app).is_some();
            workspace_marks::mark(app, RowRef(id), centred);
        },
        Report::Marks { items } => {
            let d = &mut app.drive.ui.live;
            d.marks = items
                .into_iter()
                .filter(|m| d.marked.contains(&m.id))
                .collect();
        },
        Report::Pick { block, quote, rect } => pick(app, block, quote.as_deref(), rect),
        Report::Press {} if !written(app) => workspace_marks::close_popup(app),
        Report::Escape {} => workspace_marks::close_popup(app),
        other => tracing::debug!(?other, "a live page's report has no reader here"),
    }
}
