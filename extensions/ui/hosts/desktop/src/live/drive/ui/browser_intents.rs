//! Each press in the Drive browser carried out on the live state: the scope
//! and the search, the folders, every verb on a row, the sync and the notice.

use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::drive::browser::{
    BrowserFilters, BrowserIntent, BrowserLayout, BrowserNotice, BrowserScope, BrowserSort, Editing,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::super::super::destinations::drive;
use super::super::actions::DriveRequest;
use super::browser::{
    copy_link, id_of, list, move_to, mover, open, rename, retry_upload, save_rename, send, show,
    ticket, trash_rows,
};
use super::browser_nav::{new_folder, up};
use super::browser_notice::undo;
use super::{run, share};

fn toggle_select(app: &mut LiveApp, row: RowRef) {
    let chosen = &mut app.drive.ui.browser.selected;
    if let Some(at) = chosen.iter().position(|r| r == &row) {
        chosen.remove(at);
    } else {
        chosen.push(row);
    }
}

fn copy(app: &mut LiveApp, row: &RowRef) {
    if let Some(id) = id_of(row) {
        let folder = app.drive.actions.showing.clone();
        send(
            app,
            Some(DriveRequest::Copy {
                id,
                name: None,
                folder,
                context: None,
            }),
        );
    }
}

fn restore(app: &mut LiveApp, row: &RowRef) {
    send(app, id_of(row).map(DriveRequest::Untrash));
    if matches!(
        app.drive.ui.browser.notice,
        Some(BrowserNotice::Trashed { .. })
    ) {
        app.drive.ui.browser.notice = None;
    }
}

fn selected_rows(app: &mut LiveApp) -> Vec<RowRef> {
    std::mem::take(&mut app.drive.ui.browser.selected)
}

fn load_more(app: &mut LiveApp) {
    let request = app.drive.actions.more();
    send(app, request);
}

// Why: the search field is the browser's own, so its text is read as the
// list is asked for, and clearing it asks for the scope again.
fn clear_search(app: &mut LiveApp) {
    app.drive.ui.browser.search.clear();
    list(app);
}

// Why: the sync, its problems and its folder are the Drive's own, shared by
// every page that draws them, so they are carried out as its page's intents.
fn sync(app: &mut LiveApp, intent: BrowserIntent) {
    let carried = match intent {
        BrowserIntent::ChooseSyncFolder => DriveIntent::ChooseSyncFolder,
        BrowserIntent::StopSync => DriveIntent::StopSync,
        BrowserIntent::RetrySync => DriveIntent::RetrySync,
        BrowserIntent::ToggleSyncIssues => DriveIntent::ToggleSyncIssues,
        BrowserIntent::Resolve(row) => DriveIntent::Resolve(row),
        _ => return,
    };
    drive::intent(app, carried);
}

fn cancel_upload(app: &mut LiveApp, row: &RowRef) {
    if let Some(ticket) = ticket(row) {
        app.drive.actions.uploads.cancel(ticket);
    }
}

fn select_all(app: &mut LiveApp) {
    let all = app
        .drive
        .actions
        .items
        .iter()
        .map(|i| RowRef(i.id.to_string()))
        .collect();
    app.drive.ui.browser.selected = all;
}

fn move_selected(app: &mut LiveApp) {
    let chosen = app.drive.ui.browser.selected.clone();
    mover(app, chosen);
}

fn view_intent(app: &mut LiveApp, intent: BrowserIntent) {
    let ui = &mut app.drive.ui.browser;
    match intent {
        BrowserIntent::ToggleLayout => {
            ui.layout = match ui.layout {
                BrowserLayout::List => BrowserLayout::Grid,
                BrowserLayout::Grid => BrowserLayout::List,
            };
        },
        BrowserIntent::CycleSort => {
            ui.sort = match ui.sort {
                BrowserSort::Updated => BrowserSort::Name,
                BrowserSort::Name => BrowserSort::Type,
                BrowserSort::Type => BrowserSort::Updated,
            };
        },
        BrowserIntent::ToggleSortMenu => ui.sort_open = !ui.sort_open,
        BrowserIntent::SortBy(order) => {
            ui.sort = order;
            ui.sort_open = false;
        },
        BrowserIntent::ToggleFilters => ui.filters_open = !ui.filters_open,
        BrowserIntent::ClearFilters => ui.filters = BrowserFilters::default(),
        BrowserIntent::ToggleNewMenu => ui.new_open = !ui.new_open,
        BrowserIntent::OpenMenu(row) => ui.menu = Some(row),
        BrowserIntent::CloseMenu => ui.menu = None,
        BrowserIntent::CancelRename | BrowserIntent::CancelMove => ui.editing = Editing::Idle,
        BrowserIntent::ClearSelection => ui.selected.clear(),
        BrowserIntent::DismissNotice => ui.notice = None,
        // Why: the filters are read as the page is built, so a change of
        // them needs no read of its own.
        _ => {},
    }
}

pub(crate) fn browser(app: &mut LiveApp, intent: BrowserIntent) {
    tracing::debug!(surface = "drive-browser", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    let keeps_menu = matches!(intent, BrowserIntent::OpenMenu(_));
    if matches!(
        intent,
        BrowserIntent::NewDocument
            | BrowserIntent::NewSheet
            | BrowserIntent::NewSlides
            | BrowserIntent::NewFolder
    ) {
        app.drive.ui.browser.new_open = false;
    }
    match intent {
        BrowserIntent::ShowMine => show(app, BrowserScope::Mine),
        BrowserIntent::ShowShared => show(app, BrowserScope::Shared),
        BrowserIntent::ShowRecent => show(app, BrowserScope::Recent),
        BrowserIntent::Up => up(app),
        BrowserIntent::Open(row) => open(app, &row),
        BrowserIntent::Retry | BrowserIntent::Search => list(app),
        BrowserIntent::Upload => run::choose_files(app),
        BrowserIntent::CancelUpload(row) => cancel_upload(app, &row),
        BrowserIntent::RetryUpload(row) => retry_upload(app, &row),
        BrowserIntent::DismissUpload(_) => app.drive.actions.uploads.clear_settled(),
        BrowserIntent::Rename(row) => rename(app, &row),
        BrowserIntent::SaveRename => save_rename(app),
        BrowserIntent::Move(row) => mover(app, vec![row]),
        BrowserIntent::MoveTo(folder) => move_to(app, &folder),
        BrowserIntent::Copy(row) => copy(app, &row),
        BrowserIntent::Trash(row) => trash_rows(app, vec![row]),
        BrowserIntent::Restore(row) => restore(app, &row),
        BrowserIntent::Share(row) | BrowserIntent::Transfer(row) => share::open_on(app, &row),
        BrowserIntent::CopyLink(row) => copy_link(app, &row),
        BrowserIntent::ToggleSelect(row) => toggle_select(app, row),
        BrowserIntent::SelectAll => select_all(app),
        BrowserIntent::TrashSelected => {
            let rows = selected_rows(app);
            trash_rows(app, rows);
        },
        BrowserIntent::NewFolder => new_folder(app),
        BrowserIntent::ClearSearch => clear_search(app),
        BrowserIntent::LoadMore => load_more(app),
        BrowserIntent::UndoTrash => undo(app),
        BrowserIntent::ChooseSyncFolder
        | BrowserIntent::StopSync
        | BrowserIntent::RetrySync
        | BrowserIntent::ToggleSyncIssues
        | BrowserIntent::Resolve(_) => sync(app, intent),
        BrowserIntent::MoveSelected => move_selected(app),
        // Why: the instance offers no access request route (N13), and the
        // conversation's scope needs the context the session is bound to.
        BrowserIntent::AskForAccess | BrowserIntent::ShowConversation => {},
        other => view_intent(app, other),
    }
    if !keeps_menu {
        app.drive.ui.browser.menu = None;
    }
}
