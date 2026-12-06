//! What the Drive section holds of the instance's documents: an entry of a
//! folder, the path to it, a document's body as its kind reads, its comments
//! and its revisions.

use chrono::{DateTime, Utc};

use crate::row::RowRef;

/// Which set of documents the list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DriveScope {
    #[default]
    Recent,
    Mine,
    Shared,
}

impl DriveScope {
    pub const ALL: [Self; 3] = [Self::Recent, Self::Mine, Self::Shared];
}

/// How a document's content reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reading {
    Markdown,
    Text,
    // Why: the page the instance renders of an office document.
    Page,
    Unreadable,
}

/// What a document is, as its row's glyph and its reader need to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum DocKind {
    Markdown,
    Text,
    Word,
    Slides,
    Sheet,
    Pdf,
    Image,
    #[default]
    Other,
}

impl DocKind {
    // Why: the instance names a document's format ("markdown", "docx") and
    // its media type; the format wins, the media type settles the rest.
    #[must_use]
    pub fn of(format: &str, mime: &str) -> Self {
        match format.to_ascii_lowercase().as_str() {
            "markdown" | "md" => return Self::Markdown,
            "docx" | "doc" | "odt" => return Self::Word,
            "pptx" | "ppt" => return Self::Slides,
            "xlsx" | "xls" | "csv" | "tsv" => return Self::Sheet,
            "pdf" => return Self::Pdf,
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" => return Self::Image,
            "text" | "txt" | "json" | "yaml" | "yml" | "toml" | "xml" | "html" | "htm" | "py"
            | "rs" | "js" | "ts" | "sh" | "sql" | "css" | "log" | "ini" | "env" => {
                return Self::Text;
            },
            _ => {},
        }
        let mime = mime.to_ascii_lowercase();
        let mime = mime.split(';').next().unwrap_or_default().trim();
        match mime {
            "application/vnd.google-apps.document" => return Self::Word,
            "application/vnd.google-apps.spreadsheet" => return Self::Sheet,
            "application/vnd.google-apps.presentation" => return Self::Slides,
            "application/json"
            | "application/xml"
            | "application/x-yaml"
            | "application/yaml"
            | "application/toml"
            | "application/javascript"
            | "application/x-sh" => {
                return Self::Text;
            },
            _ => {},
        }
        if mime.ends_with("+json") || (mime.ends_with("+xml") && !mime.starts_with("image/")) {
            Self::Text
        } else if mime.contains("markdown") {
            Self::Markdown
        } else if mime.contains("wordprocessingml") || mime.contains("msword") {
            Self::Word
        } else if mime.contains("presentationml") || mime.contains("powerpoint") {
            Self::Slides
        } else if mime.contains("spreadsheetml") || mime.contains("excel") {
            Self::Sheet
        } else if mime == "application/pdf" {
            Self::Pdf
        } else if mime.starts_with("image/") {
            Self::Image
        } else if mime.starts_with("text/") {
            Self::Text
        } else {
            Self::Other
        }
    }

    #[must_use]
    pub const fn template(self) -> Option<&'static str> {
        match self {
            Self::Markdown => Some("blank-markdown"),
            Self::Text => Some("blank-text"),
            Self::Word => Some("blank-docx"),
            Self::Sheet => Some("blank-xlsx"),
            Self::Slides => Some("blank-pptx"),
            Self::Pdf | Self::Image | Self::Other => None,
        }
    }

    #[must_use]
    pub const fn reading(self) -> Reading {
        match self {
            Self::Markdown => Reading::Markdown,
            Self::Word | Self::Slides | Self::Sheet => Reading::Page,
            // Why: a file of no known kind is read as text; the host settles
            // whether its bytes are text and offers the download when not.
            Self::Text | Self::Other => Reading::Text,
            Self::Pdf | Self::Image => Reading::Unreadable,
        }
    }
}

/// What the person may do with an entry, least first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Access {
    #[default]
    View,
    Comment,
    Edit,
    Share,
    Own,
}

impl Access {
    // Why: the levels a person can be given; owning is handed over, not shared.
    pub const GRANTABLE: [Self; 4] = [Self::View, Self::Comment, Self::Edit, Self::Share];

    #[must_use]
    pub const fn words(self) -> super::words::DriveSay {
        use super::words::DriveSay as W;
        match self {
            Self::View => W::LevelView,
            Self::Comment => W::LevelComment,
            Self::Edit => W::LevelEdit,
            Self::Share => W::LevelShare,
            Self::Own => W::LevelOwn,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryKind {
    Folder,
    Document(DocKind),
}

/// A folder or a document by its reference, so a host knows which call a
/// change is without reading the list back.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Target {
    Folder(RowRef),
    Document(RowRef),
}

impl Target {
    #[must_use]
    pub const fn id(&self) -> &RowRef {
        match self {
            Self::Folder(id) | Self::Document(id) => id,
        }
    }
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: RowRef,
    pub kind: EntryKind,
    pub name: String,
    pub owner: String,
    pub modified: Option<DateTime<Utc>>,
    pub size: Option<u64>,
    pub access: Access,
}

impl Entry {
    #[must_use]
    pub const fn is_folder(&self) -> bool {
        matches!(self.kind, EntryKind::Folder)
    }

    #[must_use]
    pub fn target(&self) -> Target {
        if self.is_folder() {
            Target::Folder(self.id.clone())
        } else {
            Target::Document(self.id.clone())
        }
    }
}

/// A folder on the path to the one shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    pub id: RowRef,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SortKey {
    #[default]
    Name,
    Modified,
    Kind,
}

/// The list's order; folders always stand before documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Order {
    pub key: SortKey,
    pub descending: bool,
}

/// One read of a folder: its entries and whether another page follows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Listing {
    pub entries: Vec<Entry>,
    pub more: bool,
}

/// The page the instance rendered of an office document, for the host's web
/// pane; the policy is the one the instance sent with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedPage {
    pub html: String,
    pub policy: Option<String>,
}

/// One comment on the open document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub id: RowRef,
    pub author: String,
    pub body: String,
    pub at: Option<DateTime<Utc>>,
    pub resolved: bool,
    pub reply: bool,
    // Why: the place in the body the comment is pinned to, as the host
    // names it (a node of the document); `None` for the whole document.
    pub anchor: Option<String>,
    // Why: the comment a reply answers; `None` for a thread's first.
    pub parent: Option<RowRef>,
}

/// Which threads of the open document are listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CommentFilter {
    #[default]
    Open,
    Resolved,
}

/// One revision of the open document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub id: RowRef,
    pub author: String,
    pub message: Option<String>,
    pub at: Option<DateTime<Utc>>,
    // Why: an agent's revision is said as one.
    pub by_agent: bool,
}

/// What opening a document answered about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveOpened {
    pub id: RowRef,
    pub name: String,
    pub kind: DocKind,
    pub access: Access,
    pub path: Option<String>,
    pub head: RowRef,
}
