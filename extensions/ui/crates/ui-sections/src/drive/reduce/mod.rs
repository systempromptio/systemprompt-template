//! How the Drive moves: an intent from a view, an answer from the host.
//!
//! Nothing here reads a clock, a network or a store, and nothing draws: a
//! reducer changes [`DriveState`] and hands the host a [`DriveRequest`]
//! through the port.

mod answers;
mod browse;
mod edits;
mod reader;
mod share;

use systemprompt_ui_components::locale::Locale;

use super::intent::DriveIntent;
use super::port::{DrivePort, DriveRequest};
use super::state::{DrivePage, DriveSheet, DriveState};

pub use answers::answer;

// Why: the folder shown read again; the rows drawn stay until it answers.
pub(super) fn reread<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let request = DriveRequest::Read {
        scope: s.scope,
        folder: s.folder().cloned(),
        query: s.query.clone(),
    };
    port.request(request);
}

// Why: another folder, scope or search: nothing of the last one stays drawn.
pub(super) fn read_afresh<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    s.entries = None;
    s.more = false;
    s.loading_more = false;
    s.failed = None;
    s.selected = None;
    s.optimism.clear();
    reread(port);
}

// Why: the Drive chosen as a destination: the list in the host's language,
// read again, with whatever was open closed.
pub fn enter<P: DrivePort>(port: &mut P, locale: Locale) {
    let s = port.drive();
    s.locale = locale;
    s.page = DrivePage::List;
    s.reader = None;
    s.sheet = DriveSheet::None;
    s.notice = None;
    s.failed = None;
    reread(port);
}

fn back<P: DrivePort>(port: &mut P) {
    let s: &mut DriveState = port.drive();
    if s.sheet.is_open() {
        s.sheet = DriveSheet::None;
    } else if s.page != DrivePage::List {
        s.page = DrivePage::List;
        s.reader = None;
    } else if s.is_selecting() {
        s.selected = None;
    } else if s.is_searching() {
        browse::clear_search(port);
    } else {
        browse::up(port);
    }
}

// Why: one intent taken in: the section moves, and what it needs of the
// host goes out as requests.
pub fn dispatch<P: DrivePort>(port: &mut P, intent: DriveIntent) {
    use DriveIntent as I;
    match intent {
        I::Show(scope) => browse::show(port, scope),
        I::Open(id) => browse::open(port, &id),
        I::OpenCrumb(to) => browse::open_crumb(port, to.as_ref()),
        I::Up => browse::up(port),
        I::Search => browse::search(port),
        I::ClearSearch => browse::clear_search(port),
        I::AskSort => port.drive().sheet = DriveSheet::Sort,
        I::SortBy(key) => browse::sort_by(port.drive(), key),
        I::Refresh => {
            port.drive().failed = None;
            reread(port);
        },
        I::More => browse::more(port),
        I::ToggleMenu(id) => browse::toggle_menu(port.drive(), id),
        I::CloseSheet => port.drive().sheet = DriveSheet::None,
        I::AskCreate => port.drive().sheet = DriveSheet::Create,
        I::AskNewFolder | I::AskNewDocument | I::AskRename(_) | I::SubmitName => {
            edits::name(port, intent);
        },
        I::Upload => edits::upload(port),
        I::AskMove(_)
        | I::AskCopy(_)
        | I::AskMoveSelected
        | I::PickerOpen(_)
        | I::PickerUp
        | I::PickerConfirm => edits::picker(port, intent),
        I::AskTrash(_) | I::AskTrashSelected | I::ConfirmTrash | I::UndoTrash => {
            edits::trash(port, intent);
        },
        I::DismissTrashed => port.drive().trashed = None,
        I::Select(_) | I::ToggleSelect(_) | I::SelectAll | I::ClearSelection => {
            browse::select(port.drive(), intent);
        },
        I::Back => back(port),
        I::RetryBody
        | I::ShowComments
        | I::SendComment
        | I::SettleComment(_)
        | I::ShowRevisions
        | I::ViewRevision(_)
        | I::AskRestoreRevision(_)
        | I::ConfirmRestoreRevision => reader::dispatch(port, intent),
        I::AskShare(_)
        | I::FindPeople
        | I::SetLevel(_)
        | I::ShareWith(_)
        | I::InviteTyped
        | I::Revoke(_)
        | I::CreateLink
        | I::CopyMadeLink
        | I::RevokeLink(_)
        | I::RevokeInvite(_) => share::dispatch(port, intent),
        I::DismissNotice => port.drive().notice = None,
    }
}
