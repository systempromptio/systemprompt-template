//! Each press in the open document's workspace carried out: Back, a
//! comment, a reply, a thread settled, the comment filter and a revision
//! restored go through the Drive section; the panes, the drawer, Present,
//! the pages of a PDF and the share panel are the window's own.

use systemprompt_ui_sections::drive::model::{Access, CommentFilter as Filter};
use systemprompt_ui_sections::drive::{DriveIntent as I, DriveNoticeTitle, DrivePage, dispatch};
use systemprompt_ui_views::components::anchored_popover::Anchor;
use systemprompt_ui_views::components::drawer_tabs::DrawerTab;
use systemprompt_ui_views::components::mention_field::MentionState;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::drive::workspace::{
    WorkspaceIntent, WorkspaceReport, composer_note, outline_fits,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::destinations::drive;
use super::super::super::{LiveApp, work};
use super::super::actions;
use super::browser_notice::refuse;
use super::workspace_layout::{download, go_to, open_id, open_tab, page, present, toggle_info};
use super::{share, workspace, workspace_marks, workspace_place};

// Why: the document closes in the section and in the window together.
pub(super) fn close(app: &mut LiveApp) {
    dispatch(app, I::CloseSheet);
    if app.drive.section.page != DrivePage::List {
        dispatch(app, I::Back);
    }
    drive::intent(app, DriveIntent::ClosePreview);
}

// Why: the popup shows over the middle of the window; the paragraph's own
// place is the view's, and the node it names is the section's anchor.
fn comment_on(app: &mut LiveApp, row: &RowRef) {
    let Ok(paragraph) = row.0.parse() else {
        return;
    };
    let anchor = workspace::anchor_of(app, paragraph);
    dispatch(app, I::CommentOn(anchor.clone()));
    let frame = app.window.frame;
    let ui = &mut app.drive.ui.workspace;
    ui.comment_on = Some(paragraph);
    ui.comment_node = anchor;
    ui.popup_thread = None;
    ui.popup.offer(Anchor {
        x: frame.width / 2.0,
        y: frame.height / 2.0,
        w: f32::default(),
        h: f32::default(),
    });
}

fn send_comment(app: &mut LiveApp) {
    let ui = &mut app.drive.ui.workspace;
    let typed = std::mem::take(&mut ui.note.text);
    ui.note = TextEdit::default();
    let body = if typed.trim().is_empty() {
        ui.popup.draft().to_owned()
    } else {
        typed
    };
    ui.popup.close();
    ui.comment_on = None;
    let anchor = ui.comment_node.take();
    dispatch(app, I::CommentOn(anchor));
    app.drive.section.commenting = TextEdit::new(body);
    dispatch(app, I::SendComment);
}

// Why: the field keeps what was typed until the section hears the reply
// land, so a refusal leaves it to send again.
fn send_reply(app: &mut LiveApp) {
    let typed = app.drive.ui.workspace.reply.edit.text.clone();
    if reply_held(app, &typed) {
        return;
    }
    app.drive.section.replying = TextEdit::new(typed);
    dispatch(app, I::SendReply);
}

// Why: a reply naming someone without access waits while the author may
// not share, the way the disabled Send says; Mod+Enter is held the same.
fn reply_held(app: &LiveApp, typed: &str) -> bool {
    open_id(app).is_some_and(|(id, name)| {
        let doc = workspace::document(app, &id, &name);
        composer_note(typed, &doc.people, &doc.unshared, doc.can_share).is_some_and(|n| n.blocked)
    })
}

fn reply_to(app: &mut LiveApp, row: Option<RowRef>) {
    app.drive.ui.workspace.reply = MentionState::default();
    dispatch(app, row.map_or(I::CancelReply, I::ReplyTo));
}

// Why: a press on Resolve settles an open thread and Reopen a resolved one;
// the section toggles, so a press that does not match the thread's current
// state does nothing.
fn settle(app: &mut LiveApp, row: RowRef, reopen: bool) {
    let resolved = app
        .drive
        .section
        .reader
        .as_ref()
        .and_then(|r| r.comments.as_ref())
        .and_then(|all| all.iter().find(|c| c.id.0 == row.0))
        .map(|c| c.resolved);
    if resolved == Some(reopen) {
        dispatch(app, I::SettleComment(row));
    }
}

// Why: the restore goes against the head the reader saw, so an edit landed
// since is refused rather than overwritten.
fn restore(app: &mut LiveApp, row: RowRef) {
    let allowed = app
        .drive
        .section
        .reader
        .as_ref()
        .and_then(|r| r.opened.as_ref())
        .is_some_and(|o| o.access >= Access::Edit);
    if !allowed {
        refuse(app, DriveNoticeTitle::Restored);
        return;
    }
    dispatch(app, I::AskRestoreRevision(row));
    dispatch(app, I::ConfirmRestoreRevision);
}

fn section(app: &mut LiveApp, intent: WorkspaceIntent) {
    match intent {
        WorkspaceIntent::Back => close(app),
        WorkspaceIntent::Rename => workspace_place::place(app, false),
        WorkspaceIntent::Move => workspace_place::place(app, true),
        WorkspaceIntent::Restore(row) => restore(app, row),
        WorkspaceIntent::CommentOn(row) => comment_on(app, &row),
        WorkspaceIntent::SendComment => send_comment(app),
        WorkspaceIntent::ReplyTo(row) => reply_to(app, Some(row)),
        WorkspaceIntent::SendReply => send_reply(app),
        WorkspaceIntent::CancelReply => reply_to(app, None),
        WorkspaceIntent::Resolve(row) => settle(app, row, false),
        WorkspaceIntent::Reopen(row) => settle(app, row, true),
        WorkspaceIntent::ShowOpenComments => dispatch(app, I::FilterComments(Filter::Open)),
        WorkspaceIntent::ShowResolvedComments => {
            dispatch(app, I::FilterComments(Filter::Resolved));
        },
        _ => {},
    }
}

pub(crate) const fn report(app: &mut LiveApp, report: WorkspaceReport) {
    match report {
        WorkspaceReport::ResizeOutline(width) => super::workspace_panes::resize(app, width),
        WorkspaceReport::SettleOutline => super::workspace_panes::settle(app),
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
    // Why: where the rail has no room the chord does what the bar's toggle
    // does there: the outline opens as a flyout over the page.
    let room = (super::draw::width(app), work::centre::side_shown(app));
    let flyout = centred && !outline_fits(current().tokens(false), room);
    let panes = &mut app.drive.ui.workspace.panes;
    match intent {
        WorkspaceIntent::ToggleMore => app.drive.ui.workspace.more = !app.drive.ui.workspace.more,
        WorkspaceIntent::CloseMore => app.drive.ui.workspace.more = false,
        WorkspaceIntent::ToggleNameMenu => {
            let ui = &mut app.drive.ui.workspace;
            ui.name_menu = !ui.name_menu;
        },
        WorkspaceIntent::OpenTab(tab) => {
            if tab == DrawerTab::Comments {
                workspace_marks::close_popup(app);
            }
            open_tab(app, tab, centred);
        },
        WorkspaceIntent::OpenInDrive => work::pane_doc::open_in_drive(app),
        WorkspaceIntent::ToggleDrawer if centred => work::centre::toggle_side(app),
        WorkspaceIntent::OpenThread(row) => workspace_marks::mark(app, row, centred),
        WorkspaceIntent::SelectThread(row) => workspace_marks::select(app, row),
        WorkspaceIntent::ClosePopup => workspace_marks::close_popup(app),
        WorkspaceIntent::ToggleOutline if flyout => panes.over = !panes.over,
        WorkspaceIntent::ToggleOutline => panes.outline = !panes.outline,
        WorkspaceIntent::OpenOutline => panes.over = true,
        WorkspaceIntent::CloseOutline => panes.over = false,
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
        WorkspaceIntent::ExportPdf => actions::export_open(app, actions::ExportAs::Pdf),
        WorkspaceIntent::ExportMarkdown => actions::export_open(app, actions::ExportAs::Markdown),
        WorkspaceIntent::AskAgent => actions::ask_open(app),
        WorkspaceIntent::PreviousPage => page(app, false),
        WorkspaceIntent::NextPage => page(app, true),
        other => section(app, other),
    }
}
