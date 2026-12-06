//! What the open document's workspace draws, as the host hands it over: the
//! document's name and who has it open, its index, its body in the shape its
//! format reads in, its comment threads with where each is anchored, its
//! details and history, and which panes show.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::mention_field::Person;
use systemprompt_ui_components::theme::rune::Pixels;

use crate::drive::{CommentLine, RevisionLine, ThreadAct};
use crate::editor::DocSave;
use crate::transcript::RowRef;

/// The document open in the workspace.
#[derive(Debug, Clone)]
pub struct WorkspaceDocument {
    pub id: RowRef,
    pub name: String,
    pub locale: Locale,
    pub presence: Vec<DocPresence>,
    pub can_comment: bool,
    pub can_share: bool,
    pub can_rename: bool,
    pub can_move: bool,
    // Why: Restore is offered on every revision but `head`, the one the
    // document already stands at.
    pub can_restore: bool,
    pub head: Option<RowRef>,
    pub outline: Vec<DocHeading>,
    pub reading: Option<usize>,
    // Why: the part each paragraph (each block while editing) is drawn as,
    // which a press on its heading or its thread scrolls into view, and the
    // field such a press focuses while editing.
    pub blocks: Vec<String>,
    pub focus: Option<String>,
    pub body: DocBody,
    pub threads: DocThreads,
    pub filter: CommentFilter,
    pub comment: ThreadAct,
    pub popup: Option<CommentPopup>,
    pub selected: Option<RowRef>,
    pub people: Vec<Person>,
    // Why: the ids of the people lent who cannot see the document; a reply
    // that mentions one shares it with them as commenters.
    pub unshared: Vec<String>,
    pub facts: Vec<(String, String)>,
    pub revisions: Vec<RevisionLine>,
    pub panes: DocPanes,
    // Why: the format's short name the bar's badge shows ("MD", "PDF"),
    // empty where the host does not know it.
    pub format: String,
    // Why: where the edits stand while the session edits; none while reading.
    pub save: Option<DocSave>,
    pub menus: BarMenus,
}

/// Which of the bar's menus is open: the name's, and the More menu the
/// icon actions fold into below Regular.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BarMenus {
    pub name: bool,
    pub more: bool,
}

/// Someone else with the document open now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocPresence {
    pub id: RowRef,
    pub name: String,
}

/// One heading of the document's outline, at its level from the top one,
/// and the paragraph (the block while editing) it heads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocHeading {
    pub id: RowRef,
    pub paragraph: usize,
    pub level: u8,
    pub text: String,
}

/// The comment popup open beside a paragraph's margin: the thread pressed,
/// or none for a new comment there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentPopup {
    pub paragraph: usize,
    pub thread: Option<RowRef>,
}

/// Which of the workspace's panes show beside the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocPanes {
    pub outline: bool,
    // Why: the outline open as a flyout from the bar's toggle, where the
    // window has no room for the rail; it starts away.
    pub over: bool,
    pub drawer: bool,
    pub marks: bool,
    // Why: the width the person dragged the index to, in points; none is
    // the default, and one out of bounds is drawn within them.
    pub outline_width: Option<u32>,
    // Why: the document full screen, one page at a time, with no chrome.
    pub presenting: bool,
}

impl Default for DocPanes {
    fn default() -> Self {
        Self {
            outline: true,
            over: false,
            drawer: true,
            marks: true,
            outline_width: None,
            presenting: false,
        }
    }
}

/// The document's body as its format reads.
///
/// A PDF's page and an image come as pixels the host decodes (the PDF through
/// its rasteriser); until they land the slot shows a skeleton.
#[derive(Debug, Clone)]
pub enum DocBody {
    Loading,
    Markdown(Vec<String>),
    Text(Vec<String>),
    Image(Option<Pixels>),
    Pdf {
        page: u32,
        count: u32,
        image: Option<Pixels>,
    },
    Unknown,
    // Why: a format this device has no reader for (a PDF without pdfium),
    // offered for download instead.
    Unviewable,
    Failed {
        cause: String,
    },
    // Why: a read that opening again cannot mend (the file is gone from the
    // instance), said without the advice to retry.
    Missing {
        cause: String,
    },
}

impl DocBody {
    // Why: comments anchor to paragraphs; a PDF, an image and an unknown
    // file take none.
    #[must_use]
    pub const fn takes_comments(&self) -> bool {
        matches!(self, Self::Markdown(_) | Self::Text(_))
    }

    // Why: over a body that could not be read, the read or edit switch and
    // a live session's chip promise something the page cannot give.
    #[must_use]
    pub const fn unread(&self) -> bool {
        matches!(self, Self::Failed { .. } | Self::Missing { .. })
    }
}

/// Which threads the Comments tab lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CommentFilter {
    #[default]
    Open,
    Resolved,
}

/// Where a thread sits on the document.
///
/// The paragraph it marks and the words it quotes; `paragraph` is `None` once
/// the words are gone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadAnchor {
    pub paragraph: Option<usize>,
    pub quote: String,
}

/// One comment thread of the open document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocThread {
    pub id: RowRef,
    pub anchor: Option<ThreadAnchor>,
    pub comments: Vec<CommentLine>,
    pub resolved: bool,
    pub replying: bool,
    pub reply: ThreadAct,
    pub resolve: ThreadAct,
}

impl DocThread {
    #[must_use]
    pub fn marks(&self, paragraph: usize) -> bool {
        !self.resolved && self.paragraph() == Some(paragraph)
    }

    #[must_use]
    pub fn paragraph(&self) -> Option<usize> {
        self.anchor.as_ref().and_then(|a| a.paragraph)
    }
}

/// The open document's threads as the read stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DocThreads {
    #[default]
    Loading,
    Ready(Vec<DocThread>),
    Failed {
        cause: String,
    },
}

impl DocThreads {
    #[must_use]
    pub fn list(&self) -> &[DocThread] {
        match self {
            Self::Ready(list) => list,
            _ => &[],
        }
    }
}
