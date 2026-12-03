//! The knowledge base as a section: the spaces as a drill-down of pages, a
//! search with the answer beside it, one page read in one of its languages,
//! and what a person who may write does to it (a new page, an edit, the
//! bin). A host serves [`KnowledgePort`] and answers through [`answer`].

pub mod intent;
pub mod model;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod state;
pub mod words;

pub use intent::KnowledgeIntent;
pub use model::{PageNode, PageRead, Reply, SearchHit, SpaceRow};
pub use port::{Asked, KnowledgeAnswer, KnowledgePort, KnowledgeRequest, Wrote};
pub use problem::{Capability, KnowledgeProblem};
pub use reduce::{answer, dispatch, enter};
pub use state::{
    Answering, KnowledgeLoad, KnowledgeNotice, KnowledgeOver, KnowledgeState, PageOpen, Place,
    Writing,
};
pub use words::KnowledgeSay;
