//! A Drive document in the centre column.
//!
//! While the Drive is the section in hand its open document is drawn there,
//! and the document's drawer is the working pane's subject
//! ([`WorkSubject::DocumentSide`]) when asked for.

use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent, WorkSubject};

use super::super::destinations::drive::OpenDocument;
use super::super::{LiveApp, Page};
use super::intents::work;

#[must_use]
pub fn document(app: &LiveApp) -> Option<&OpenDocument> {
    if app.page == Page::Section(DestinationView::Drive) {
        app.drive.open.as_ref()
    } else {
        None
    }
}

// Why: the document the window shows, in the centre or in the open pane.
#[must_use]
pub fn in_view(app: &LiveApp) -> Option<String> {
    if let Some(open) = document(app) {
        return Some(open.id.to_string());
    }
    match app.work.pane.current() {
        Some(WorkSubject::Document { id, .. } | WorkSubject::DocumentSide { id, .. })
            if app.work.side.open =>
        {
            Some(id.clone())
        },
        _ => None,
    }
}

#[must_use]
pub fn side_shown(app: &LiveApp) -> bool {
    app.work.side.open
        && matches!(
            app.work.pane.current(),
            Some(WorkSubject::DocumentSide { .. })
        )
}

fn side_of(open: &OpenDocument) -> WorkSubject {
    WorkSubject::DocumentSide {
        id: open.id.to_string(),
        title: open.name.clone(),
    }
}

pub fn show_side(app: &mut LiveApp) {
    if let Some(subject) = document(app).map(side_of) {
        work(app, WorkIntent::Open(subject));
    }
}

pub fn toggle_side(app: &mut LiveApp) {
    if side_shown(app) {
        work(app, WorkIntent::Close);
    } else {
        show_side(app);
    }
}

// Why: a drawer never outlives its document, and follows the centre to
// another one.
pub fn settle_side(app: &mut LiveApp) {
    if !matches!(
        app.work.pane.current(),
        Some(WorkSubject::DocumentSide { .. })
    ) {
        return;
    }
    let want = document(app).map(side_of);
    if app.work.pane.current() == want.as_ref() {
        return;
    }
    let shown = app.work.side.open;
    app.work.pane.close();
    match want {
        Some(subject) if shown => {
            app.work.pane.open(subject);
            super::follow(app);
        },
        _ => work(app, WorkIntent::Close),
    }
}
