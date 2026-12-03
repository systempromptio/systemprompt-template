//! What the knowledge base holds between presses: the spaces and where the
//! drill-down stands, the search and its answer, the open page, and the one
//! thing that may stand over the page (a new page's title, an edit, the
//! question before the bin).

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::{PageNode, PageRead, SearchHit, SpaceRow};
use super::problem::KnowledgeProblem;
use super::words::KnowledgeSay;
use crate::row::RowRef;

/// Where one reading stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KnowledgeLoad {
    #[default]
    Idle,
    Loading,
    Ready,
    Failed(KnowledgeProblem),
}

/// The answer beside the search.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Answering {
    #[default]
    None,
    Asking,
    Answered {
        text: String,
        sources: Vec<(u32, SearchHit)>,
    },
    NotFound,
    Failed(KnowledgeProblem),
}

/// The page open over the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageOpen {
    pub id: RowRef,
    pub page: Option<PageRead>,
    pub load: KnowledgeLoad,
}

/// The one thing standing over the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KnowledgeOver {
    New,
    Edit,
    Bin,
}

/// A change in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Writing {
    Create,
    Save,
    Bin,
}

/// What was last done or refused, said once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeNotice {
    Created,
    Saved,
    Binned,
    Refused(KnowledgeProblem),
}

impl KnowledgeNotice {
    #[must_use]
    pub fn text(self, locale: Locale) -> String {
        let key = match self {
            Self::Created => KnowledgeSay::DidCreate,
            Self::Saved => KnowledgeSay::DidSave,
            Self::Binned => KnowledgeSay::DidBin,
            Self::Refused(problem) => return problem.text(locale),
        };
        key.text(locale).to_owned()
    }
}

/// Where the drill-down stands: a space, or a page of it, and what is
/// directly under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place<'a> {
    pub space: &'a SpaceRow,
    pub page: Option<&'a PageNode>,
    pub nodes: Vec<&'a PageNode>,
}

impl Place<'_> {
    #[must_use]
    pub fn name(&self) -> &str {
        self.page
            .map_or(self.space.name.as_str(), |page| page.title.as_str())
    }
}

/// Everything the knowledge base holds.
#[derive(Debug, Clone, Default)]
pub struct KnowledgeState {
    pub locale: Locale,
    pub load: KnowledgeLoad,
    pub spaces: Vec<SpaceRow>,
    // Why: the drill-down path: a space first, then pages.
    pub trail: Vec<RowRef>,
    pub query: TextEdit,
    pub searched: KnowledgeLoad,
    pub hits: Vec<SearchHit>,
    pub text_only: bool,
    pub answer: Answering,
    pub opened: Option<PageOpen>,
    pub over: Option<KnowledgeOver>,
    pub writing: Option<Writing>,
    pub title: TextEdit,
    pub body: TextEdit,
    // Why: a page is not sent without a title.
    pub needs_title: bool,
    pub notice: Option<KnowledgeNotice>,
}

impl KnowledgeState {
    // Why: None at the top, where the spaces themselves are listed.
    #[must_use]
    pub fn place(&self) -> Option<Place<'_>> {
        self.place_at(&self.trail)
    }

    // Why: one level above where the drill-down stands.
    #[must_use]
    pub fn above(&self) -> Option<Place<'_>> {
        let (_, rest) = self.trail.split_last()?;
        self.place_at(rest)
    }

    fn place_at(&self, trail: &[RowRef]) -> Option<Place<'_>> {
        let (first, pages) = trail.split_first()?;
        let space = self.spaces.iter().find(|space| &space.id == first)?;
        let parent = pages.last();
        Some(Place {
            space,
            page: parent.and_then(|id| space.nodes.iter().find(|node| &node.id == id)),
            nodes: space
                .nodes
                .iter()
                .filter(|node| node.parent.as_ref() == parent)
                .collect(),
        })
    }

    #[must_use]
    pub fn has_pages(&self, id: &RowRef) -> bool {
        self.spaces
            .iter()
            .flat_map(|space| &space.nodes)
            .any(|node| node.parent.as_ref() == Some(id))
    }

    #[must_use]
    pub fn page(&self) -> Option<&PageRead> {
        self.opened.as_ref()?.page.as_ref()
    }

    // Why: a page is added where the drill-down stands, in a space this
    // account may write to.
    #[must_use]
    pub fn may_add(&self) -> bool {
        self.place().is_some_and(|place| place.space.may_write)
    }
}
