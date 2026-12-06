//! Each press in the Drive browser carried out on the live state: turned
//! into the section's intents and dispatched through its port, except the
//! sync and its folder, which are the window's own, and the share panel,
//! which the open document's workspace still draws.

use systemprompt_ui_sections::drive::model::{DocKind, DriveScope, SortKey};
use systemprompt_ui_sections::drive::{DriveIntent as I, DriveSheet, Layout, dispatch};
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::drive::browser::{
    BrowserFilters, BrowserIntent as B, BrowserSort, DocType,
};

use super::super::super::LiveApp;
use super::super::super::destinations::drive;
use super::super::actions;
use super::browser::{create, go, refilter, ticket};
use super::browser_nav::{new_folder, open};
use super::share;

// Why: the sync, its problems and its folder are the Drive's own, shared by
// every page that draws them, so they are carried out as its page's intents.
fn sync(app: &mut LiveApp, intent: B) {
    let carried = match intent {
        B::ChooseSyncFolder => DriveIntent::ChooseSyncFolder,
        B::StopSync => DriveIntent::StopSync,
        B::RetrySync => DriveIntent::RetrySync,
        B::ToggleSyncIssues => DriveIntent::ToggleSyncIssues,
        B::Resolve(row) => DriveIntent::Resolve(row),
        _ => return,
    };
    drive::intent(app, carried);
}

const fn key_of(sort: BrowserSort) -> SortKey {
    match sort {
        BrowserSort::Updated => SortKey::Modified,
        BrowserSort::Name => SortKey::Name,
        BrowserSort::Type => SortKey::Kind,
    }
}

fn toggle(open: bool, ask: I) -> I {
    if open { I::CloseSheet } else { ask }
}

fn close(open: bool) -> Vec<I> {
    if open {
        vec![I::CloseSheet]
    } else {
        Vec::new()
    }
}

fn carried(app: &LiveApp, intent: B) -> Vec<I> {
    let s = &app.drive.section;
    let sheet = &s.sheet;
    match intent {
        B::ShowMine => vec![I::Show(DriveScope::Mine)],
        B::ShowShared => vec![I::Show(DriveScope::Shared)],
        B::ShowRecent => vec![I::Show(DriveScope::Recent)],
        B::Up => vec![I::Up],
        B::ToggleLayout => vec![I::SetLayout(match s.layout {
            Layout::List => Layout::Grid,
            Layout::Grid => Layout::List,
        })],
        B::CycleSort => vec![I::SortBy(match s.order.key {
            SortKey::Modified => SortKey::Name,
            SortKey::Name => SortKey::Kind,
            SortKey::Kind => SortKey::Modified,
        })],
        B::ToggleSortMenu => vec![toggle(matches!(sheet, DriveSheet::Sort), I::AskSort)],
        B::SortBy(order) => vec![I::SortBy(key_of(order))],
        B::ToggleFilters => vec![I::ToggleFilters],
        B::Refilter => refilter(app),
        B::ToggleNewMenu => vec![toggle(matches!(sheet, DriveSheet::Create), I::AskCreate)],
        B::Upload => vec![I::Upload],
        B::CancelUpload(row) => ticket(app, &row).map(I::CancelUpload).into_iter().collect(),
        B::RetryUpload(row) => ticket(app, &row).map(I::RetryUpload).into_iter().collect(),
        B::DismissUpload(_) => vec![I::DismissUploads],
        B::OpenMenu(row) => {
            if matches!(sheet, DriveSheet::Menu(open) if open == &row) {
                Vec::new()
            } else {
                vec![I::ToggleMenu(row)]
            }
        },
        B::CloseMenu => close(matches!(sheet, DriveSheet::Menu(_))),
        B::Rename(row) => vec![I::AskRename(row)],
        B::SaveRename => vec![I::SubmitName],
        B::CancelRename => close(matches!(sheet, DriveSheet::Name(_))),
        B::Move(row) => vec![I::AskMove(row)],
        B::MoveTo(row) => vec![I::PickerOpen(row)],
        B::CancelMove => close(matches!(sheet, DriveSheet::Move(_))),
        B::Copy(row) => vec![I::AskCopy(row)],
        // Why: the browser offers Undo after a trash rather than asking first.
        B::Trash(row) => vec![I::AskTrash(row), I::ConfirmTrash],
        B::TrashSelected => vec![I::AskTrashSelected, I::ConfirmTrash],
        B::Restore(row) => vec![I::Restore(row)],
        B::CopyLink(row) => vec![I::CopyLink(row)],
        B::ToggleSelect(row) => vec![I::ToggleSelect(row)],
        B::SelectAll => vec![I::SelectAll],
        B::ClearSelection => vec![I::ClearSelection],
        B::MoveSelected => vec![I::AskMoveSelected],
        B::Retry => vec![I::Refresh],
        B::Search => vec![I::Search],
        B::ClearSearch => vec![I::ClearSearch],
        B::LoadMore => vec![I::More],
        B::DismissNotice => vec![I::DismissNotice, I::DismissTrashed],
        B::UndoTrash => vec![I::UndoTrash],
        // Why: the rest are carried out by `browser` itself.
        _ => Vec::new(),
    }
}

// Why: after a press, a selection emptied by its last box ends, so a press
// on a name opens again; a row's menu closes unless the press opened it.
fn settle(app: &mut LiveApp, keeps_menu: bool) {
    let s = &app.drive.section;
    if s.selected.as_ref().is_some_and(Vec::is_empty) {
        dispatch(app, I::ClearSelection);
    }
    if !keeps_menu && matches!(app.drive.section.sheet, DriveSheet::Menu(_)) {
        dispatch(app, I::CloseSheet);
    }
}

pub(crate) fn browser(app: &mut LiveApp, intent: B) {
    tracing::debug!(surface = "drive-browser", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    let keeps_menu = matches!(intent, B::OpenMenu(_));
    match intent {
        B::ChooseSyncFolder | B::StopSync | B::RetrySync | B::ToggleSyncIssues | B::Resolve(_) => {
            sync(app, intent);
        },
        B::Share(row) | B::Transfer(row) => share::open_on(app, &row),
        B::Open(row) => open(app, row),
        B::NewDocument => create(app, Some(DocKind::Markdown), DocType::Document),
        B::NewSheet => create(app, Some(DocKind::Sheet), DocType::Sheet),
        B::NewSlides => create(app, Some(DocKind::Slides), DocType::Slides),
        B::NewFolder => new_folder(app),
        B::ClearFilters => {
            app.drive.ui.browser.filters = BrowserFilters::default();
            go(app, [I::ClearFilters]);
        },
        // Why: the instance offers no access request route (N13), and the
        // conversation's scope needs the context the session is bound to.
        B::AskForAccess | B::ShowConversation => {},
        B::RetryLeave => super::super::edit::retry_leave(app),
        B::ExportPdf(row) => actions::export_row(app, &row, actions::ExportAs::Pdf),
        B::ExportMarkdown(row) => actions::export_row(app, &row, actions::ExportAs::Markdown),
        B::AskAgent(row) => actions::ask_row(app, &row),
        B::DismissNotice => {
            app.drive.ui.edit.unsaved = None;
            go(app, [I::DismissNotice, I::DismissTrashed]);
        },
        other => {
            let intents = carried(app, other);
            go(app, intents);
        },
    }
    settle(app, keeps_menu);
}
