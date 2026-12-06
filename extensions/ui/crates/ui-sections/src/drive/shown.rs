//! What the list draws of the entries held: rows or tiles, the kinds and
//! owners it is narrowed to, the rows in the order chosen with every change
//! on its way already shown, and the files being brought in.

use super::model::{DocKind, Entry, EntryKind, SortKey};
use super::problem::DriveProblem;
use super::state::{DrivePending, DriveState, Ticket};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Layout {
    #[default]
    List,
    Grid,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Filters {
    pub kinds: Vec<DocKind>,
    pub owners: Vec<String>,
}

impl Filters {
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.kinds.is_empty() && self.owners.is_empty()
    }

    #[must_use]
    pub fn admits(&self, entry: &Entry) -> bool {
        let kind = match entry.kind {
            EntryKind::Folder => self.kinds.is_empty(),
            EntryKind::Document(kind) => self.kinds.is_empty() || self.kinds.contains(&kind),
        };
        kind && (self.owners.is_empty() || self.owners.contains(&entry.owner))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadStage {
    Sending,
    Done,
    Failed(DriveProblem),
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upload {
    pub ticket: Ticket,
    pub name: String,
    pub sent: u64,
    pub total: u64,
    pub stage: UploadStage,
}

impl Upload {
    #[must_use]
    pub const fn is_settled(&self) -> bool {
        !matches!(self.stage, UploadStage::Sending)
    }
}

const fn kind_of(entry: &Entry) -> Option<DocKind> {
    match entry.kind {
        EntryKind::Folder => None,
        EntryKind::Document(kind) => Some(kind),
    }
}

impl DriveState {
    pub fn upload(&mut self, ticket: Ticket) -> Option<&mut Upload> {
        self.uploads
            .iter_mut()
            .find(|upload| upload.ticket == ticket)
    }

    #[must_use]
    pub fn is_uploading(&self) -> bool {
        self.uploads.iter().any(|upload| !upload.is_settled())
    }

    // Why: what is typed and not yet asked of the host narrows the rows
    // held by name, so the list answers each key before the search lands.
    #[must_use]
    pub fn search_due(&self) -> bool {
        self.search.text.trim() != self.query
    }

    fn typed_admits(&self, entry: &Entry) -> bool {
        let typed = self.search.text.trim();
        if typed.is_empty() || !self.search_due() {
            return true;
        }
        entry.name.to_lowercase().contains(&typed.to_lowercase())
    }

    #[must_use]
    pub fn shown(&self) -> Vec<Entry> {
        let mut rows: Vec<Entry> = self
            .entries
            .iter()
            .flatten()
            .filter_map(|entry| match self.pending(&entry.id) {
                Some(DrivePending::Removed) => None,
                Some(DrivePending::Renamed(name)) => Some(Entry {
                    name: name.clone(),
                    ..entry.clone()
                }),
                None => Some(entry.clone()),
            })
            .filter(|entry| self.filters.admits(entry))
            .filter(|entry| self.typed_admits(entry))
            .collect();
        let order = self.order;
        rows.sort_by(|a, b| {
            let by_name = a.name.to_lowercase().cmp(&b.name.to_lowercase());
            let by_key = match order.key {
                SortKey::Name => by_name,
                SortKey::Modified => a.modified.cmp(&b.modified),
                SortKey::Kind => kind_of(a).cmp(&kind_of(b)).then(by_name),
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
