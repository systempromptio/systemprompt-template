//! Each press in the Drive browser carried out on the live state.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::drive::browser::{
    BrowserFilters, BrowserIntent, BrowserLayout, BrowserScope, BrowserSort, Editing,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::super::actions::DriveRequest;
use super::browser::{
    copy_link, each_selected, id_of, list, move_to, mover, open, rename, retry_upload, save_rename,
    send, show, ticket, trash,
};
use super::{run, share};

fn up(app: &mut LiveApp) {
    if matches!(app.drive.ui.browser.scope, BrowserScope::Folder { .. }) {
        show(app, BrowserScope::Mine);
    }
}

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

fn trash_one(app: &mut LiveApp, id: &DocumentId) {
    trash(app, id);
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
        BrowserIntent::ToggleFilters => ui.filters_open = !ui.filters_open,
        BrowserIntent::ClearFilters => ui.filters = BrowserFilters::default(),
        BrowserIntent::ToggleNewMenu => ui.new_open = !ui.new_open,
        BrowserIntent::OpenMenu(row) => ui.menu = Some(row),
        BrowserIntent::CloseMenu => ui.menu = None,
        BrowserIntent::CancelRename | BrowserIntent::CancelMove => ui.editing = Editing::Idle,
        BrowserIntent::ClearSelection => ui.selected.clear(),
        // Why: the filters are read as the page is built, so a change of
        // them needs no read of its own; New is owed a create request.
        _ => {},
    }
}

pub(crate) fn browser(app: &mut LiveApp, intent: BrowserIntent) {
    tracing::debug!(surface = "drive-browser", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    let keeps_menu = matches!(intent, BrowserIntent::OpenMenu(_));
    match intent {
        BrowserIntent::ShowMine => show(app, BrowserScope::Mine),
        BrowserIntent::ShowShared => show(app, BrowserScope::Shared),
        BrowserIntent::ShowRecent => show(app, BrowserScope::Recent),
        BrowserIntent::Up => up(app),
        BrowserIntent::Open(row) => open(app, &row),
        BrowserIntent::Retry => list(app),
        BrowserIntent::Upload => run::choose_files(app),
        BrowserIntent::CancelUpload(row) => cancel_upload(app, &row),
        BrowserIntent::RetryUpload(row) => retry_upload(app, &row),
        BrowserIntent::DismissUpload(_) => app.drive.actions.uploads.clear_settled(),
        BrowserIntent::Rename(row) => rename(app, &row),
        BrowserIntent::SaveRename => save_rename(app),
        BrowserIntent::Move(row) => mover(app, vec![row]),
        BrowserIntent::MoveTo(folder) => move_to(app, &folder),
        BrowserIntent::Copy(row) => copy(app, &row),
        BrowserIntent::Trash(row) => {
            if let Some(id) = id_of(&row) {
                trash(app, &id);
            }
        },
        BrowserIntent::Restore(row) => restore(app, &row),
        BrowserIntent::Share(row) | BrowserIntent::Transfer(row) => share::open_on(app, &row),
        BrowserIntent::CopyLink(row) => copy_link(app, &row),
        BrowserIntent::ToggleSelect(row) => toggle_select(app, row),
        BrowserIntent::SelectAll => select_all(app),
        BrowserIntent::TrashSelected => each_selected(app, trash_one),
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
