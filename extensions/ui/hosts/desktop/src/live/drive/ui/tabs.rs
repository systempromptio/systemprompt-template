//! The open documents' tabs: one added as a document opens, shown, closed,
//! moved and stepped through.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::drag_list::{move_item, step};
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::tabs::{DocTab, DocTabKind, TabIntent};
use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::{LiveApp, work};
use super::workspace::DocFace;

// Why: a document opened anywhere gets its tab, its glyph as its format
// reads, and becomes what the share panel and the workspace speak of.
pub fn opened(app: &mut LiveApp, id: &DocumentId, title: &str) {
    let kind = match super::workspace::face(app, id) {
        DocFace::Sheet => DocTabKind::Sheet,
        DocFace::Slides => DocTabKind::Deck,
        DocFace::Workspace | DocFace::Live => DocTabKind::Text,
    };
    let ui = &mut app.drive.ui;
    if !ui.tabs.tabs.iter().any(|t| &t.id == id) {
        ui.tabs.tabs.push(DocTab {
            id: id.clone(),
            title: title.to_owned(),
            kind,
        });
    }
    ui.tabs.selected = Some(id.clone());
    if ui.share.document.as_ref() != Some(id) {
        ui.share.document = Some(id.clone());
        ui.share.open = false;
        ui.workspace.page = 1;
    }
}

fn show(app: &mut LiveApp, at: usize) {
    let Some(tab) = app.drive.ui.tabs.tabs.get(at).cloned() else {
        return;
    };
    app.drive.ui.tabs.overflow = false;
    let subject = WorkSubject::Document {
        id: tab.id.to_string(),
        title: tab.title,
    };
    work::work(app, WorkIntent::Open(subject));
}

fn position(app: &LiveApp, row: &RowRef) -> Option<usize> {
    app.drive
        .ui
        .tabs
        .tabs
        .iter()
        .position(|t| t.id.as_str() == row.0)
}

fn selected(app: &LiveApp) -> Option<usize> {
    let tabs = &app.drive.ui.tabs;
    tabs.tabs
        .iter()
        .position(|t| Some(&t.id) == tabs.selected.as_ref())
}

fn close(app: &mut LiveApp, row: &RowRef) {
    let Some(at) = position(app, row) else {
        return;
    };
    let shown = selected(app) == Some(at);
    app.drive.ui.tabs.tabs.remove(at);
    if !shown {
        return;
    }
    app.drive.ui.tabs.selected = None;
    if app.drive.ui.tabs.tabs.is_empty() {
        app.drive.open = None;
        let list = WorkSubject::Destination(DestinationView::Drive);
        work::work(app, WorkIntent::Open(list));
    } else {
        show(app, at.min(app.drive.ui.tabs.tabs.len() - 1));
    }
}

fn cycle(app: &mut LiveApp, later: bool) {
    let count = app.drive.ui.tabs.tabs.len();
    if count == 0 {
        return;
    }
    let at = selected(app).unwrap_or_default();
    let next = if later {
        (at + 1) % count
    } else {
        (at + count - 1) % count
    };
    show(app, next);
}

fn shift(app: &mut LiveApp, row: &RowRef, later: bool) {
    if let Some(at) = position(app, row) {
        step(&mut app.drive.ui.tabs.tabs, at, later);
    }
}

pub(crate) fn tab(app: &mut LiveApp, intent: TabIntent) {
    match intent {
        TabIntent::Select(row) => {
            if let Some(at) = position(app, &row) {
                show(app, at);
            }
        },
        TabIntent::Close(row) => close(app, &row),
        TabIntent::MoveEarlier(row) => shift(app, &row, false),
        TabIntent::MoveLater(row) => shift(app, &row, true),
        TabIntent::Next => cycle(app, true),
        TabIntent::Previous => cycle(app, false),
        TabIntent::ToggleOverflow => app.drive.ui.tabs.overflow = !app.drive.ui.tabs.overflow,
    }
}

// Why: the drag list's drop, from one place in the strip to another. Its
// indices are into the tabs the strip shows, read back through the split it
// was drawn with; the split reads sizes only, which the scheme leaves alone.
pub(crate) fn moved(app: &mut LiveApp, from: usize, to: usize) {
    let size = SizeClass::from_width(app.window.frame.width);
    let t = size.tokens(current().tokens(app.dark(false)));
    let (shown, _) = app.drive.ui.tabs.split(t, (super::draw::width(app), size));
    if let (Some(&from), Some(&to)) = (shown.get(from), shown.get(to)) {
        move_item(&mut app.drive.ui.tabs.tabs, from, to);
    }
}
