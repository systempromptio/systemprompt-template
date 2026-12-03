//! What the knowledge document page draws, in the view's own types.
//!
//! The host maps core's knowledge wire types onto these: the document and
//! its variant, the space's property schema with the variant's values, its
//! files and the reader's level.

use systemprompt_ui_components::locale::{Elapsed, Locale};

use crate::knowledge::language::KnowledgeLanguages;
use crate::knowledge::modes::KnowledgeModes;
use crate::transcript::RowRef;

/// Where the page stands with the server.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum KnowledgeLoad {
    // Why: no document is open; the tree has the reader's attention.
    #[default]
    Nothing,
    Loading,
    Ready,
    // Why: the last copy is drawn, marked as such, and edits wait.
    Offline,
    Refused {
        reason: String,
    },
    Failed {
        cause: String,
    },
}

/// One folder or space above the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentCrumb {
    pub id: RowRef,
    pub title: String,
}

/// A property's value, typed as the space declares it.
#[derive(Debug, Clone, PartialEq)]
pub enum PropertyField {
    Flag(bool),
    // Why: integers, floats, short and long text, dates, people and links
    // are edited as words; the host checks and converts them on save.
    Words {
        kind: WordsKind,
        value: String,
    },
    Choice {
        options: Vec<PropertyChoice>,
        value: Option<String>,
    },
    Tags {
        options: Vec<PropertyChoice>,
        values: Vec<String>,
    },
}

/// What kind of words a words property holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordsKind {
    Integer,
    Float,
    Text,
    Char,
    Date,
    Datetime,
    User,
    Link,
}

/// One option of a choice or tags property: its stored value and label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyChoice {
    pub value: String,
    pub label: String,
}

/// One typed property of the document's variant.
#[derive(Debug, Clone, PartialEq)]
pub struct KnowledgeProperty {
    pub name: String,
    pub label: String,
    pub field: PropertyField,
}

/// One file of the document; `inline` files are shown in the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentFile {
    pub id: RowRef,
    pub name: String,
    pub size_bytes: u64,
    pub inline: bool,
}

/// The variant's revision and who wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRevision {
    pub number: i32,
    pub by: Option<String>,
    pub ago: Elapsed,
}

/// Where an edit's save stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DocumentSave {
    #[default]
    Clean,
    Dirty,
    Saving,
    Saved,
    // Why: the server answered a newer revision than the one edited.
    Conflict {
        theirs: DocumentRevision,
    },
    Failed {
        cause: String,
    },
    Offline,
}

/// The open knowledge document and the page's own state.
#[derive(Debug, Clone, PartialEq)]
pub struct KnowledgeDocumentPage {
    pub locale: Locale,
    pub load: KnowledgeLoad,
    pub space: String,
    pub trail: Vec<DocumentCrumb>,
    pub title: String,
    pub body: String,
    pub revision: Option<DocumentRevision>,
    pub properties: Vec<KnowledgeProperty>,
    pub files: Vec<DocumentFile>,
    pub modes: KnowledgeModes,
    pub languages: KnowledgeLanguages,
    pub properties_open: bool,
    pub choosing: Option<String>,
    pub save: DocumentSave,
    pub confirm_discard: bool,
}

impl KnowledgeDocumentPage {
    #[must_use]
    pub fn new(locale: Locale) -> Self {
        Self {
            locale,
            load: KnowledgeLoad::Nothing,
            space: String::new(),
            trail: Vec::new(),
            title: String::new(),
            body: String::new(),
            revision: None,
            properties: Vec::new(),
            files: Vec::new(),
            modes: KnowledgeModes {
                locale,
                ..KnowledgeModes::default()
            },
            languages: KnowledgeLanguages {
                locale,
                ..KnowledgeLanguages::default()
            },
            properties_open: true,
            choosing: None,
            save: DocumentSave::Clean,
            confirm_discard: false,
        }
    }
}

// Why: a choice or tag pick travels as one row, "property/value"; a
// property name is lowercase letters, digits and underscores, so the first
// slash splits it.
#[must_use]
pub fn property_pick(property: &str, value: &str) -> RowRef {
    RowRef(format!("{property}/{value}"))
}

#[must_use]
pub fn split_pick(pick: &RowRef) -> Option<(&str, &str)> {
    pick.0.split_once('/')
}
