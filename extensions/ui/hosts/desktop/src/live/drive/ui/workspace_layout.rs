//! The open document's layout presses carried out on the window's own
//! state: Present, the page of a PDF, the heading read, the drawer and its
//! tabs, and Download through the save dialog.

use std::sync::Arc;

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::drawer_tabs::DrawerTab;
use systemprompt_ui_views::drive::workspace::DocBody;
use systemprompt_ui_views::slides::SlidesIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::{LiveApp, platform_requests, work};
use super::{workspace, workspace_live};
use crate::platform::save_dialog::SaveRequest;

pub(super) fn open_id(app: &LiveApp) -> Option<(DocumentId, String)> {
    app.drive
        .open
        .as_ref()
        .map(|o| (o.id.clone(), o.name.clone()))
}

// Why: a deck presents its own slides; the workspace's presenting view
// has no body for one and said the file does not show here.
pub(super) fn present(app: &mut LiveApp, on: bool) {
    if super::desks::deck_open(app) {
        let intent = if on {
            SlidesIntent::Present
        } else {
            SlidesIntent::ExitPresent
        };
        return super::desks::slides_intent(app, intent);
    }
    app.drive.ui.workspace.presenting = on;
    platform_requests::present(app, on);
}

fn read_text(app: &LiveApp, id: &DocumentId, name: &str) -> Option<String> {
    match workspace::document(app, id, name).body {
        DocBody::Markdown(paras) | DocBody::Text(paras) => Some(paras.join("\n\n")),
        _ => None,
    }
}

// Why: a document read as text is saved as that text, and one being edited
// as what its session holds now; another format's bytes are not held by
// the window yet.
pub(super) fn download(app: &mut LiveApp) {
    let Some((id, name)) = open_id(app) else {
        return;
    };
    let text = app
        .drive
        .ui
        .edit
        .live_markdown(&id)
        .or_else(|| read_text(app, &id, &name));
    let Some(text) = text else {
        tracing::debug!("the open document's bytes are not held to save");
        return;
    };
    let request = SaveRequest {
        title: name.clone(),
        file_name: name,
        directory: None,
    };
    platform_requests::save(app, request, Arc::from(text.into_bytes()));
}

pub(super) fn go_to(app: &mut LiveApp, row: &RowRef) {
    let Some((id, name)) = open_id(app) else {
        return;
    };
    let outline = workspace::document(app, &id, &name).outline;
    let at = outline.iter().position(|h| &h.id == row);
    app.drive.ui.workspace.reading = at;
    if let Some(block) = at.and_then(|i| outline.get(i)).map(|h| h.paragraph) {
        workspace_live::go_to(app, &id, block);
    }
}

// Why: an open PDF steps through its rendered pages; the count bounds it.
pub(super) fn page(app: &mut LiveApp, later: bool) {
    if app.drive.ui.pdf.source().is_some() {
        let pdf = &mut app.drive.ui.pdf;
        let jobs = if later {
            pdf.next_page()
        } else {
            pdf.previous_page()
        };
        super::desks::pdf_jobs(app, jobs);
        return;
    }
    let ui = &mut app.drive.ui.workspace;
    ui.page = if later {
        ui.page.saturating_add(1)
    } else {
        ui.page.saturating_sub(1).max(1)
    };
}

// Why: in the working pane the drawer is a page over the editor: Info shows
// it, and pressing again, or its own scrim, puts it away.
pub(super) fn toggle_info(app: &mut LiveApp) {
    let ui = &mut app.drive.ui.workspace;
    if ui.info && ui.drawer.page().is_open() {
        ui.info = false;
    } else {
        show_info(app);
    }
}

pub(super) fn show_info(app: &mut LiveApp) {
    let ui = &mut app.drive.ui.workspace;
    ui.info = true;
    ui.drawer.set_open(true);
}

// Why: a bar icon opens the drawer on its tab; pressed again on the tab
// already shown it puts the drawer away.
pub(super) fn open_tab(app: &mut LiveApp, tab: DrawerTab, centred: bool) {
    let ui = &mut app.drive.ui.workspace;
    let same = ui.drawer.tab() == tab;
    ui.drawer.select(tab);
    if centred {
        if same && work::centre::side_shown(app) {
            work::centre::toggle_side(app);
        } else {
            work::centre::show_side(app);
        }
        return;
    }
    if same && ui.panes.drawer && ui.drawer.is_open() {
        ui.info = false;
        ui.drawer.set_open(false);
    } else {
        ui.panes.drawer = true;
        show_info(app);
    }
}
