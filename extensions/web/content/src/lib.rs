//! The template's enrichment of core's content domain.
//!
//! Core owns `markdown_content`, its ingestion, links and search
//! (`systemprompt::content`). This crate keeps only the frontmatter fields the
//! public documentation pages render and core does not model
//! (`after_reading_this`, `related_*`, a free-text `category`), in the web
//! member's `markdown_content_enrichment` table: [`EnrichmentProcessor`] writes
//! them during core's ingestion and [`EnrichmentRepository`] reads them back.

mod processor;
mod repository;

pub use processor::EnrichmentProcessor;
pub use repository::{ContentEnrichment, EnrichmentRepository};
