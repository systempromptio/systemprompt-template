//! Each press in the open document's workspace carried out on the live
//! state: the panes, Present, the page of a PDF, a new comment and a reply,
//! a thread resolved or reopened, and Share.

use std::sync::Arc;

use systemprompt_identifiers::{DocumentCommentId, DocumentId};
use systemprompt_models::documents::client::DriveAnchor;
use systemprompt_ui_views::components::anchored_popover::Anchor;
use systemprompt_ui_views::components::drawer_tabs::DrawerTab;
use systemprompt_ui_views::components::mention_field::MentionState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::drive::workspace::{CommentFilter, DocBody, WorkspaceIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::destinations::drive;
use super::super::super::{Effect, LiveApp, platform_requests, work};
use super::super::actions::DriveRequest;
use super::{share, workspace, workspace_place};
use crate::platform::save_dialog::SaveRequest;

fn open_id(app: &LiveApp) -> Option<(DocumentId, String)> {
    app.drive
        .open
        .as_ref()
        .map(|o| (o.id.clone(), o.name.clone()))
}

fn present(app: &mut LiveApp, on: bool) {
    app.drive.ui.workspace.presenting = on;
    platform_requests::present(app, on);
}

// Why: the popup shows over the middle of the window; the paragraph's own
// place is the view's, not the reducer's.
fn comment_on(app: &mut LiveApp, row: &RowRef) {
    let Ok(paragraph) = row.0.parse() else {
        return;
    };
    let frame = app.window.frame;
    let ui = &mut app.drive.ui.workspace;
    ui.comment_on = Some(paragraph);
    ui.popup.offer(Anchor {
        x: frame.width / 2.0,
        y: frame.height / 2.0,
        w: f32::default(),
        h: f32::default(),
    });
}

fn send_comment(app: &mut LiveApp) {
    let Some((id, _)) = open_id(app) else {
        return;
    };
    let ui = &mut app.drive.ui.workspace;
    let typed = std::mem::take(&mut ui.note.text);
    ui.note = TextEdit::default();
    let body = if typed.trim().is_empty() {
        ui.popup.draft().to_owned()
    } else {
        typed
    };
    ui.popup.close();
    let paragraph = ui.comment_on.take().unwrap_or_default();
    if body.trim().is_empty() {
        return;
    }
    let anchor = workspace::anchor_of(app, paragraph).map(|node| DriveAnchor { node, find: None });
    app.push(Effect::DriveAction(DriveRequest::Comment {
        id,
        body,
        anchor,
        context: None,
    }));
}

fn send_reply(app: &mut LiveApp) {
    let Some((id, _)) = open_id(app) else {
        return;
    };
    let ui = &mut app.drive.ui.workspace;
    let Some(parent) = ui.replying.take() else {
        return;
    };
    let body = std::mem::take(&mut ui.reply.edit.text);
    ui.reply = MentionState::default();
    let Ok(parent) = DocumentCommentId::try_new(parent.0) else {
        return;
    };
    if body.trim().is_empty() {
        return;
    }
    app.push(Effect::DriveAction(DriveRequest::Reply {
        id,
        parent,
        body,
        context: None,
    }));
}

fn resolve(app: &mut LiveApp, row: &RowRef, reopen: bool) {
    let (Some((id, _)), Ok(comment)) = (open_id(app), DocumentCommentId::try_new(row.0.clone()))
    else {
        return;
    };
    if let Some(request) = app.drive.actions.resolve(&id, &comment, reopen) {
        app.push(Effect::DriveAction(request));
    }
}

// Why: a document read as text is saved as that text; another format's
// bytes are not held by the window yet.
fn download(app: &mut LiveApp) {
    let Some((id, name)) = open_id(app) else {
        return;
    };
    let text = match workspace::document(app, &id, &name).body {
        DocBody::Markdown(paras) | DocBody::Text(paras) => paras.join("\n\n"),
        _ => {
            tracing::debug!("the open document's bytes are not held to save");
            return;
        },
    };
    let request = SaveRequest {
        title: name.clone(),
        file_name: name,
        directory: None,
    };
    platform_requests::save(app, request, Arc::from(text.into_bytes()));
}

fn go_to(app: &mut LiveApp, row: &RowRef) {
    let Some((id, name)) = open_id(app) else {
        return;
    };
    let outline = workspace::document(app, &id, &name).outline;
    app.drive.ui.workspace.reading = outline.iter().position(|h| &h.id == row);
}

// Why: an open PDF steps through its rendered pages; the count bounds it.
fn page(app: &mut LiveApp, later: bool) {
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
fn toggle_info(app: &mut LiveApp) {
    let ui = &mut app.drive.ui.workspace;
    if ui.info && ui.drawer.page().is_open() {
        ui.info = false;
    } else {
        show_info(app);
    }
}

fn show_info(app: &mut LiveApp) {
    let ui = &mut app.drive.ui.workspace;
    ui.info = true;
    ui.drawer.set_open(true);
}

// Why: a bar icon opens the drawer on its tab; pressed again on the tab
// already shown it puts the drawer away.
fn open_tab(app: &mut LiveApp, tab: DrawerTab, centred: bool) {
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

pub(crate) fn workspace(app: &mut LiveApp, intent: WorkspaceIntent) {
    tracing::debug!(surface = "drive-workspace", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    let centred = work::centre::document(app).is_some();
    if !matches!(
        intent,
        WorkspaceIntent::ToggleMore | WorkspaceIntent::CloseMore
    ) {
        app.drive.ui.workspace.more = false;
    }
    if !matches!(intent, WorkspaceIntent::ToggleNameMenu) {
        app.drive.ui.workspace.name_menu = false;
    }
    let panes = &mut app.drive.ui.workspace.panes;
    match intent {
        WorkspaceIntent::ToggleMore => app.drive.ui.workspace.more = !app.drive.ui.workspace.more,
        WorkspaceIntent::CloseMore => app.drive.ui.workspace.more = false,
        WorkspaceIntent::ToggleNameMenu => {
            let ui = &mut app.drive.ui.workspace;
            ui.name_menu = !ui.name_menu;
        },
        WorkspaceIntent::OpenTab(tab) => open_tab(app, tab, centred),
        WorkspaceIntent::OpenInDrive => work::pane_doc::open_in_drive(app),
        WorkspaceIntent::ToggleDrawer if centred => work::centre::toggle_side(app),
        WorkspaceIntent::OpenThread(_) if centred => {
            app.drive.ui.workspace.filter = CommentFilter::Open;
            app.drive.ui.workspace.drawer.select(DrawerTab::Comments);
            work::centre::show_side(app);
        },
        WorkspaceIntent::Back => drive::intent(app, DriveIntent::ClosePreview),
        WorkspaceIntent::ToggleOutline => panes.outline = !panes.outline,
        WorkspaceIntent::ToggleMarks => panes.marks = !panes.marks,
        WorkspaceIntent::ToggleDrawer => toggle_info(app),
        WorkspaceIntent::GoToHeading(row) => go_to(app, &row),
        WorkspaceIntent::Present => present(app, true),
        WorkspaceIntent::ExitPresent => present(app, false),
        WorkspaceIntent::Share => {
            if let Some((id, _)) = open_id(app) {
                share::open_on(app, &RowRef(id.to_string()));
            }
        },
        WorkspaceIntent::Download => download(app),
        WorkspaceIntent::Rename => workspace_place::place(app, false),
        WorkspaceIntent::Move => workspace_place::place(app, true),
        WorkspaceIntent::Restore(row) => workspace_place::restore(app, &row),
        WorkspaceIntent::PreviousPage => page(app, false),
        WorkspaceIntent::NextPage => page(app, true),
        WorkspaceIntent::CommentOn(row) => comment_on(app, &row),
        WorkspaceIntent::SendComment => send_comment(app),
        WorkspaceIntent::OpenThread(_) => {
            app.drive.ui.workspace.drawer.select(DrawerTab::Comments);
            show_info(app);
            app.drive.ui.workspace.filter = CommentFilter::Open;
        },
        WorkspaceIntent::ReplyTo(row) => {
            let ui = &mut app.drive.ui.workspace;
            ui.replying = Some(row);
            ui.reply = MentionState::default();
        },
        WorkspaceIntent::SendReply => send_reply(app),
        WorkspaceIntent::CancelReply => {
            let ui = &mut app.drive.ui.workspace;
            ui.replying = None;
            ui.reply = MentionState::default();
        },
        WorkspaceIntent::Resolve(row) => resolve(app, &row, false),
        WorkspaceIntent::Reopen(row) => resolve(app, &row, true),
        WorkspaceIntent::ShowOpenComments => app.drive.ui.workspace.filter = CommentFilter::Open,
        WorkspaceIntent::ShowResolvedComments => {
            app.drive.ui.workspace.filter = CommentFilter::Resolved;
        },
    }
}
