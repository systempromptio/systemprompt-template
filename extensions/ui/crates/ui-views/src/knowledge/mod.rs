//! The knowledge base views: authored document trees in spaces, searched
//! and asked, which `DynWork` calls Brain.
//!
//! The views are pure: each takes its own view model (the host maps core's
//! knowledge wire types onto it), draws it, and hands every press to the
//! host as an intent. The words live in one catalogue, in the four
//! languages, read from each view model's `locale`.

pub mod access;
pub mod console;
pub mod document;
pub mod language;
pub mod model;
pub mod modes;
mod page;
pub mod search;
pub(crate) mod strings;
pub mod tree;

pub use model::{KnowledgeRead, KnowledgeRight, SpaceOrigin};
pub use page::{ACCESS_WIDTH, KNOWLEDGE_PAGE_KEY, KnowledgeColumns, knowledge_page};
