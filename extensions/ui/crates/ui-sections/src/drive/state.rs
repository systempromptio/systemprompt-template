//! The Drive as one window or one phone holds it: the scope and the folder
//! shown, the entries last read, the search and the order, what is selected,
//! the one sheet open over the page, the open document, and every change
//! drawn before the host has kept it.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::{
    Comment, Crumb, DocKind, DriveScope, Entry, Opened, Order, RenderedPage, Revision, SortKey,
    Target,
};
use super::problem::{DriveNotice, DriveProblem};
use super::sharing::ShareState;
use crate::row::RowRef;

/// One change on its way to the host, so its answer finds what it changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ticket(pub(super) u64);

/// Which of the Drive's pages is shown.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DrivePage {
    #[default]
    List,
    Document(RowRef),
}

/// What a name is being asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameAsk {
    NewFolder,
    NewDocument,
    Rename(Target),
}

/// The name form: a new folder's or document's name, or an entry's new one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameForm {
    pub ask: NameAsk,
    pub error: Option<DriveProblem>,
}

/// The folder picker a move or a copy chooses its destination in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovePicker {
    pub moving: Vec<Target>,
    pub copy: bool,
    // Why: the folders opened inside the picker, the last the one offered.
    pub trail: Vec<Crumb>,
    // Why: `None` until the host's read of the folder answers.
    pub folders: Option<Vec<Crumb>>,
    pub failed: Option<DriveProblem>,
}

/// What a confirmation is about to move to the trash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrashAsk {
    One(Target),
    Selected,
}

/// The one thing open over the page: a sheet on a phone, a menu or a dialog
/// on a desktop.
#[derive(Debug, Clone, Default)]
pub enum DriveSheet {
    #[default]
    None,
    Menu(RowRef),
    Create,
    Sort,
    Name(NameForm),
    Move(MovePicker),
    Trash(TrashAsk),
    Share(Box<ShareState>),
    Comments,
    Revisions,
    RestoreRevision(RowRef),
}

impl DriveSheet {
    #[must_use]
    pub const fn is_open(&self) -> bool {
        !matches!(self, Self::None)
    }
}

/// A change drawn before the host has kept it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pending {
    Renamed(String),
    Removed,
}

/// One change sent to the host, kept until its answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Optimism {
    pub ticket: Ticket,
    pub id: RowRef,
    pub pending: Pending,
    // Why: kept by the host; drawn until its next read shows it.
    pub settled: bool,
}

/// The body of the open document, as its kind reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Body {
    #[default]
    Loading,
    Markdown(String),
    Text(String),
    Page(RenderedPage),
    // Why: a kind with nothing to read here (a picture, an archive).
    Unreadable,
    Failed(DriveProblem),
}

/// The open document.
#[derive(Debug, Clone, Default)]
pub struct Reader {
    pub id: RowRef,
    pub name: String,
    pub kind: DocKind,
    // Why: `None` until the host's read of the document answers.
    pub opened: Option<Opened>,
    pub body: Body,
    pub comments: Option<Vec<Comment>>,
    pub sending: bool,
    pub revisions: Option<Vec<Revision>>,
    pub revisions_failed: Option<DriveProblem>,
    // Why: the earlier revision the body shows, `None` at the head.
    pub viewing: Option<RowRef>,
    // Why: the last restore waits for a person's review instead of landing.
    pub restore_proposed: bool,
}

impl Reader {
    #[must_use]
    pub fn open_comments(&self) -> usize {
        self.comments
            .as_ref()
            .map_or(0, |all| all.iter().filter(|c| !c.resolved).count())
    }
}

/// What was just moved to the trash, so it can be put back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trashed {
    pub ids: Vec<RowRef>,
    pub name: String,
}

/// The Drive section.
#[derive(Debug, Clone, Default)]
pub struct DriveState {
    pub locale: Locale,
    pub scope: DriveScope,
    // Why: the folders opened from the top, the last the one shown.
    pub trail: Vec<Crumb>,
    // Why: `None` until the host's first read of this folder answers.
    pub entries: Option<Vec<Entry>>,
    pub more: bool,
    pub loading_more: bool,
    pub failed: Option<DriveProblem>,
    pub search: TextEdit,
    // Why: the query the entries shown answer.
    pub query: String,
    pub order: Order,
    // Why: `Some` while rows are being picked, empty before the first pick.
    pub selected: Option<Vec<RowRef>>,
    pub sheet: DriveSheet,
    // Why: what is typed into the open sheet's field: a name, a person to
    // find, a comment. They stand here so a view always has a field to lend.
    pub naming: TextEdit,
    pub people: TextEdit,
    pub commenting: TextEdit,
    pub page: DrivePage,
    pub reader: Option<Reader>,
    pub optimism: Vec<Optimism>,
    pub uploading: Option<String>,
    pub trashed: Option<Trashed>,
    pub notice: Option<DriveNotice>,
    pub tickets: u64,
}

impl DriveState {
    pub const fn ticket(&mut self) -> Ticket {
        self.tickets += 1;
        Ticket(self.tickets)
    }

    #[must_use]
    pub fn folder(&self) -> Option<&RowRef> {
        self.trail.last().map(|crumb| &crumb.id)
    }

    #[must_use]
    pub fn entry(&self, id: &RowRef) -> Option<&Entry> {
        self.entries.as_ref()?.iter().find(|entry| &entry.id == id)
    }

    #[must_use]
    pub fn is_selected(&self, id: &RowRef) -> bool {
        self.selected.as_ref().is_some_and(|ids| ids.contains(id))
    }

    #[must_use]
    pub const fn is_selecting(&self) -> bool {
        self.selected.is_some()
    }

    #[must_use]
    pub fn is_searching(&self) -> bool {
        !self.query.is_empty()
    }

    fn pending(&self, id: &RowRef) -> Option<&Pending> {
        self.optimism
            .iter()
            .rev()
            .find(|change| &change.id == id)
            .map(|change| &change.pending)
    }

    // Why: the rows as the page draws them: every change on its way already
    // shown, folders first, then in the order chosen.
    #[must_use]
    pub fn shown(&self) -> Vec<Entry> {
        let mut rows: Vec<Entry> = self
            .entries
            .iter()
            .flatten()
            .filter_map(|entry| match self.pending(&entry.id) {
                Some(Pending::Removed) => None,
                Some(Pending::Renamed(name)) => Some(Entry {
                    name: name.clone(),
                    ..entry.clone()
                }),
                None => Some(entry.clone()),
            })
            .collect();
        let order = self.order;
        rows.sort_by(|a, b| {
            let by_key = match order.key {
                SortKey::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                SortKey::Modified => a.modified.cmp(&b.modified),
            };
            let by_key = if order.descending {
                by_key.reverse()
            } else {
                by_key
            };
            b.is_folder().cmp(&a.is_folder()).then(by_key)
        });
        rows
    }
}
