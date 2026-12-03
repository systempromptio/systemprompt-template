//! Brain as `DynWork` names it: the knowledge base's spaces and documents,
//! drawn in the centre as their own page beside core's Brain.
//!
//! The tree (children drawn as a row first opens, new, rename, move by drag,
//! trash and restore), the search with its answer card, the open document
//! (its properties, files, modes, languages and the Markdown editor with its
//! save, conflict and discard) and the access panel, all read and written
//! through `systemprompt_knowledge_entry::client` as the signed-in account.
//! A change is drawn at once and put back, with its failure named, when the
//! instance refuses it.

mod access;
mod access_intents;
mod console;
mod console_view;
mod document;
mod document_intents;
mod document_view;
mod draw;
mod effect;
mod events;
mod files;
mod follow;
mod guard;
mod keys;
#[cfg(test)]
mod leave_tests;
mod properties;
mod run;
mod search;
mod service;
mod stream;
#[cfg(test)]
mod tests;
mod tree;
mod tree_intents;
mod words;

use systemprompt_models::knowledge::exchange::{
    KnowledgeTree, KnowledgeTreeEntry, KnowledgeTreeSpace,
};
use systemprompt_ui_views::components::drag_list::DragState;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::frame::Destination;
use systemprompt_ui_views::knowledge::tree::TrashShelf;
use systemprompt_ui_views::transcript::RowRef;

use super::{LiveApp, Page};

pub use access::{AccessDesk, access_view};
pub use access_intents::{access_intent, add_field, toggle_access};
pub use console::{ConsoleDesk, console_intent, console_page, open_console, slug};
pub use document::DocDesk;
pub use document_intents::{document_intent, language_intent, modes_intent};
pub use document_view::document_page;
pub use draw::{centre_page, page};
pub use effect::{DocumentRead, KnowledgeCall, KnowledgeEffect, KnowledgeEvent, KnowledgeProblem};
pub use events::on_event;
pub use files::{add_files, choose_files};
pub use guard::{Leave, may_leave};
pub use keys::page_key;
pub use run::run;
pub use search::{SearchDesk, search_intent, search_page};
pub use service::{KnowledgeLine, carry};
pub use stream::{DownloadDesk, SLICE, StreamStop, cancel_download, stream_into, write_stream};
pub use tree::doc_tree;
pub use tree_intents::{moved, read_tree, tree_intent};
pub use words::KnowledgeHostWords;

pub const ID: &str = "knowledge";

/// A tree change drawn before the instance has taken it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreePending {
    Title(String),
    Moved {
        parent: Option<String>,
        index: usize,
    },
    Trashed,
    Restored,
}

/// One tree change sent, kept until the next read of the tree shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeChange {
    pub ticket: u64,
    pub document: String,
    pub pending: TreePending,
    pub settled: bool,
}

/// Brain as this window holds it: the last tree read, the tree's own
/// state, the search, the open document and the access panel.
#[derive(Debug, Default)]
pub struct KnowledgeState {
    pub wire: Option<KnowledgeTree>,
    pub problem: Option<KnowledgeProblem>,
    pub expanded: Vec<RowRef>,
    // Why: the rows whose children have been drawn once; the others show
    // theirs as not read until they open.
    pub opened: Vec<RowRef>,
    pub focus: Option<RowRef>,
    pub renaming: Option<RowRef>,
    pub rename: TextEdit,
    pub drag: DragState,
    pub trash: TrashShelf,
    pub changes: Vec<TreeChange>,
    // Why: the document a create waits on, opened and given its title when it lands.
    pub creating: Option<u64>,
    pub search: SearchDesk,
    pub doc: DocDesk,
    pub access: AccessDesk,
    pub console: ConsoleDesk,
    pub download: Option<DownloadDesk>,
    // Why: where the person was going when the unsaved guard asked.
    pub leaving: Option<Leave>,
    pub follow_round: u64,
    pub tickets: u64,
}

impl KnowledgeState {
    pub const fn ticket(&mut self) -> u64 {
        self.tickets += 1;
        self.tickets
    }

    #[must_use]
    pub fn space(&self, id: &str) -> Option<&KnowledgeTreeSpace> {
        self.wire
            .as_ref()?
            .spaces
            .iter()
            .find(|s| s.space.id.as_str() == id)
    }

    #[must_use]
    pub fn entry(&self, id: &str) -> Option<(&KnowledgeTreeSpace, &KnowledgeTreeEntry)> {
        self.wire.as_ref()?.spaces.iter().find_map(|s| {
            s.documents
                .iter()
                .find(|e| e.document.id.as_str() == id)
                .map(|e| (s, e))
        })
    }

    #[must_use]
    pub fn offline(&self) -> bool {
        self.problem == Some(KnowledgeProblem::Offline)
    }
}

#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    matches!(&app.page, Page::Destination(id) if id == ID)
}

// Why: Brain in the sidebar for a signed-in person, beside core's Brain;
// the knowledge client is always linked.
#[must_use]
pub fn entry(app: &LiveApp) -> Option<Destination> {
    if app.needs_sign_in() {
        return None;
    }
    Some(Destination {
        id: ID.to_owned(),
        label: KnowledgeHostWords::Title.text(app.locale).to_owned(),
        icon: &glyphs::FILE_TEXT,
        count: None,
        selected: is_open(app),
        unavailable: None,
    })
}

pub fn open(app: &mut LiveApp) {
    app.page = Page::Destination(ID.to_owned());
    read_tree(app);
    console::read_console(app);
    follow::start(app);
}
