//! What the knowledge view draws, as the host hands it over: where the read
//! stands, the nodes, the open node with the document shown for the
//! person's language, and the folder's access as levels.

use systemprompt_ui_components::locale::Locale;

use super::model::{KnowledgeNode, can_change};
use crate::drive::share::ShareLevel;
use crate::transcript::RowRef;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum KnowledgeRead {
    #[default]
    Loading,
    Ready,
    Failed {
        cause: String,
    },
    Denied,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum KnowledgeBody {
    #[default]
    Loading,
    Markdown {
        source: String,
        truncated: bool,
    },
    Failed {
        cause: String,
    },
    Denied,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessLine {
    pub name: String,
    pub level: ShareLevel,
    pub through: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnowledgeAccess {
    pub mine: Option<ShareLevel>,
    pub people: Vec<AccessLine>,
}

impl KnowledgeAccess {
    #[must_use]
    pub const fn can_change(&self) -> bool {
        can_change(self.mine)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeOpen {
    pub node: RowRef,
    pub name: String,
    pub document: Option<RowRef>,
    pub shown: Locale,
    pub translated: bool,
    pub languages: Vec<Locale>,
    pub body: KnowledgeBody,
    pub access: KnowledgeAccess,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnowledgePage {
    pub read: KnowledgeRead,
    pub nodes: Vec<KnowledgeNode>,
    pub open: Option<KnowledgeOpen>,
    pub locale: Locale,
}
