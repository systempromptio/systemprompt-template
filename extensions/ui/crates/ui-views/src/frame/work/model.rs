//! The working pane's pure model: what subject it holds, the browser-style
//! history of subjects it has shown, and which of them the conversation is
//! bound to. No host types and no drawing: the host owns a [`WorkPane`] and
//! changes it from the [`super::WorkIntent`]s the views hand it.

use systemprompt_models::session::SessionId;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::strings::{WorkWords, english};

/// A destination's own view: in the centre while it is the section in hand,
/// or as a list in the pane beside the conversation about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestinationView {
    Inbox,
    Drive,
    Brain,
    Governance,
    Messages,
    Members,
}

impl DestinationView {
    const fn words(self) -> WorkWords {
        match self {
            Self::Inbox => WorkWords::Inbox,
            Self::Drive => WorkWords::Drive,
            Self::Brain => WorkWords::Brain,
            Self::Governance => WorkWords::Governance,
            Self::Messages => WorkWords::Messages,
            Self::Members => WorkWords::Members,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        english(self.words())
    }

    #[must_use]
    pub fn name_in(self, locale: Locale) -> &'static str {
        self.words().text(locale)
    }
}

/// Where a section's page is drawn: the narrow working pane beside a
/// conversation, or the centre as the section in hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Place {
    #[default]
    Pane,
    Centre,
}

/// Which of a section's two faces the centre shows: its own view, or the
/// conversation about it with its view moved to the pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionMode {
    Native,
    Chat,
}

impl SectionMode {
    // Why: the word on the switch's conversation side, in the person's
    // language; the other side is named by the section itself.
    #[must_use]
    pub fn chat_name_in(locale: Locale) -> &'static str {
        WorkWords::Chat.text(locale)
    }
}

/// The section in hand and the face of it the centre shows, which the
/// switch at the head of the centre flips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionFocus {
    pub view: DestinationView,
    pub mode: SectionMode,
}

/// The subject in hand.
///
/// Documents, facts, notices, decisions and artifacts are named by the id their
/// own store gives them, as plain text: ui-views has no typed id for them. A
/// change is a session's file by its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkSubject {
    Destination(DestinationView),
    Document { id: String, title: String },
    // Why: a document's drawer (its details, comments, history and the
    // changes proposed to it) while the document itself is in the centre.
    DocumentSide { id: String, title: String },
    Fact { id: String, title: String },
    Conversation { id: String, title: String },
    Notice { id: String, title: String },
    Decision { id: String, title: String },
    Artifact { id: String, title: String },
    Change { session: SessionId, path: String },
    SessionDetails { session: SessionId },
}

impl WorkSubject {
    // Why: What the pane's header and the subject chip call it.
    #[must_use]
    pub fn title(&self) -> &str {
        self.title_in(Locale::En)
    }

    #[must_use]
    pub fn title_in(&self, locale: Locale) -> &str {
        match self {
            Self::Destination(view) => view.name_in(locale),
            Self::Document { title, .. }
            | Self::DocumentSide { title, .. }
            | Self::Fact { title, .. }
            | Self::Conversation { title, .. }
            | Self::Notice { title, .. }
            | Self::Decision { title, .. }
            | Self::Artifact { title, .. } => title,
            Self::Change { path, .. } => path,
            Self::SessionDetails { .. } => WorkWords::SessionDetails.text(locale),
        }
    }

    // Why: Whether the conversation binds to it: a single thing a message can be
    // about, or a section as a whole (its list is in the pane only beside the
    // conversation about it). A session's change and its details are places
    // to look, so they never bind.
    #[must_use]
    pub const fn binds(&self) -> bool {
        matches!(
            self,
            Self::Destination(_)
                | Self::Document { .. }
                | Self::DocumentSide { .. }
                | Self::Fact { .. }
                | Self::Notice { .. }
                | Self::Decision { .. }
                | Self::Artifact { .. }
        )
    }
}

/// The pane's history, browser style, and the language its controls speak.
///
/// A stack of subjects and a cursor on the one shown. Opening a subject drops
/// whatever lay forward of the cursor; opening the subject already shown
/// changes nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkPane {
    stack: Vec<WorkSubject>,
    cursor: usize,
    pub locale: Locale,
}

impl WorkPane {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            stack: Vec::new(),
            cursor: 0,
            locale: Locale::En,
        }
    }

    pub fn open(&mut self, subject: WorkSubject) {
        if self.current() == Some(&subject) {
            return;
        }
        if !self.stack.is_empty() {
            self.stack.truncate(self.cursor + 1);
        }
        self.stack.push(subject);
        self.cursor = self.stack.len() - 1;
    }

    pub const fn back(&mut self) {
        if self.can_back() {
            self.cursor -= 1;
        }
    }

    pub const fn forward(&mut self) {
        if self.can_forward() {
            self.cursor += 1;
        }
    }

    #[must_use]
    pub const fn can_back(&self) -> bool {
        self.cursor > 0
    }

    #[must_use]
    pub const fn can_forward(&self) -> bool {
        self.cursor + 1 < self.stack.len()
    }

    #[must_use]
    pub fn current(&self) -> Option<&WorkSubject> {
        self.stack.get(self.cursor)
    }

    // Why: a document opened from a tool's receipt is known by id before its
    // name; once a listing names it, every place it holds in the history
    // takes that name.
    pub fn retitle(&mut self, document: &str, name: &str) {
        for subject in &mut self.stack {
            if let WorkSubject::Document { id, title } | WorkSubject::DocumentSide { id, title } =
                subject
                && id == document
                && title != name
            {
                name.clone_into(title);
            }
        }
    }

    // Why: Empties the pane and forgets its history.
    pub fn close(&mut self) {
        self.stack.clear();
        self.cursor = 0;
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    // Why: The subject the conversation is bound to: the one shown, when it
    // binds.
    #[must_use]
    pub fn bound(&self) -> Option<&WorkSubject> {
        self.current().filter(|subject| subject.binds())
    }
}
