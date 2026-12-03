//! The access panel as plain data: the target, the reader's own level, the
//! grants with where each comes from, inheritance, what is being saved or
//! failed, and the explanation of one person's access. The host maps the
//! knowledge base's answers onto these; the view only reads them.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::AccessWords as W;
use crate::transcript::RowRef;

/// A level a grant gives; `NoAccess` only takes inherited access away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum GrantLevel {
    NoAccess,
    #[default]
    Read,
    Write,
    Manage,
}

impl GrantLevel {
    pub const ALL: [Self; 4] = [Self::Read, Self::Write, Self::Manage, Self::NoAccess];

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::NoAccess => "none",
            Self::Read => "read",
            Self::Write => "write",
            Self::Manage => "manage",
        }
    }

    #[must_use]
    pub fn word(self, locale: Locale) -> &'static str {
        let key = match self {
            Self::NoAccess => W::LevelNone,
            Self::Read => W::LevelRead,
            Self::Write => W::LevelWrite,
            Self::Manage => W::LevelManage,
        };
        key.text(locale)
    }
}

/// Who a grant names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GrantSubjectKind {
    #[default]
    User,
    Role,
    Group,
}

impl GrantSubjectKind {
    pub const ALL: [Self; 3] = [Self::User, Self::Role, Self::Group];

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Role => "role",
            Self::Group => "group",
        }
    }

    #[must_use]
    pub fn word(self, locale: Locale) -> &'static str {
        match self {
            Self::User => W::KindUser,
            Self::Role => W::KindRole,
            Self::Group => W::KindGroup,
        }
        .text(locale)
    }

    #[must_use]
    pub fn add_word(self, locale: Locale) -> &'static str {
        match self {
            Self::User => W::AddPerson,
            Self::Role => W::AddRole,
            Self::Group => W::AddGroup,
        }
        .text(locale)
    }
}

/// A person, role or group, by its id and the name shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantSubject {
    pub kind: GrantSubjectKind,
    pub id: String,
    pub name: String,
}

impl GrantSubject {
    // Why: one key per subject across kinds, so a role and a user of the
    // same id stay apart; intents name a row by it.
    #[must_use]
    pub fn row(&self) -> RowRef {
        RowRef(format!("{}-{}", self.kind.key(), self.id))
    }
}

/// Where a grant shown on the target comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantSource {
    Own,
    Inherited { from: String },
}

/// One line of the panel: a subject, its level and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessGrantLine {
    pub subject: GrantSubject,
    pub level: GrantLevel,
    pub source: GrantSource,
}

/// What the panel is about: a whole space, or one document in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeGrantTarget {
    Space,
    Document { parent: String },
}

/// Whether the panel has its answer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AccessPhase {
    #[default]
    Loading,
    Ready,
    // Why: what was loaded stays shown, read-only; `saved` is the host's
    // words for when, in the app's language.
    Offline {
        saved: String,
    },
    Refused,
    Failed {
        cause: String,
    },
}

/// One reason a person reaches the target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExplainVia {
    Own,
    Inherited { from: String },
    Role { name: String },
    Group { name: String },
    Owner,
    Admin,
    Cut { from: String },
}

/// A reason and the level it gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainStep {
    pub via: ExplainVia,
    pub level: GrantLevel,
}

/// How one person's effective access resolves, as the host computed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessExplanation {
    pub row: RowRef,
    pub person: String,
    pub level: Option<GrantLevel>,
    pub steps: Vec<ExplainStep>,
}

/// The access panel of one space or document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeAccessView {
    pub locale: Locale,
    pub name: String,
    pub space: String,
    pub target: KnowledgeGrantTarget,
    pub phase: AccessPhase,
    pub inherit: bool,
    pub mine: Option<GrantLevel>,
    pub mirror: bool,
    pub grants: Vec<AccessGrantLine>,
    pub levels_open: Option<RowRef>,
    pub kind: GrantSubjectKind,
    pub kinds_open: bool,
    pub pending: Vec<RowRef>,
    pub adding: bool,
    pub failure: Option<String>,
    pub asking_inherit_off: bool,
    pub explanation: Option<AccessExplanation>,
}

impl KnowledgeAccessView {
    pub fn new(name: impl Into<String>, space: impl Into<String>, locale: Locale) -> Self {
        Self {
            locale,
            name: name.into(),
            space: space.into(),
            target: KnowledgeGrantTarget::Space,
            phase: AccessPhase::Loading,
            inherit: true,
            mine: None,
            mirror: false,
            grants: Vec::new(),
            levels_open: None,
            kind: GrantSubjectKind::User,
            kinds_open: false,
            pending: Vec::new(),
            adding: false,
            failure: None,
            asking_inherit_off: false,
            explanation: None,
        }
    }

    // Why: a change is offered only with the answer in hand, online, to a
    // manager, on a document not mirrored from Git.
    #[must_use]
    pub fn can_manage(&self) -> bool {
        self.mine == Some(GrantLevel::Manage) && !self.mirror && self.phase == AccessPhase::Ready
    }

    #[must_use]
    pub fn is_pending(&self, row: &RowRef) -> bool {
        self.pending.contains(row)
    }

    #[must_use]
    pub fn lede(&self) -> String {
        let l = self.locale;
        let mine = if self.mirror {
            self.mine.map(|m| m.min(GrantLevel::Read))
        } else {
            self.mine
        };
        let role = mine.unwrap_or(GrantLevel::NoAccess).word(l);
        let key = match self.target {
            KnowledgeGrantTarget::Space => W::LedeSpace,
            KnowledgeGrantTarget::Document { .. } => W::LedeDocument,
        };
        key.say(l, &[("role", role)])
    }

    #[must_use]
    pub fn source_words(&self, source: &GrantSource) -> String {
        let l = self.locale;
        match (source, &self.target) {
            (GrantSource::Inherited { from }, _) => {
                W::FromSpace.say(l, &[("space", from.as_str())])
            },
            (GrantSource::Own, KnowledgeGrantTarget::Space) => W::FromThisSpace.text(l).to_owned(),
            (GrantSource::Own, KnowledgeGrantTarget::Document { .. }) => {
                W::FromDoc.text(l).to_owned()
            },
        }
    }
}
