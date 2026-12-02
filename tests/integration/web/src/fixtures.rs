//! Shared row builders. Kept deliberately minimal: every test owns its own
//! database, so fixtures only need to satisfy NOT NULL columns and leave the
//! interesting fields to the caller.

use chrono::{TimeZone, Utc};
use systemprompt::content::models::CreateContentParams;
use systemprompt::identifiers::SourceId;

pub(crate) fn content_params(slug: &str, source: &SourceId) -> CreateContentParams {
    CreateContentParams::new(
        slug.to_owned(),
        format!("Title for {slug}"),
        format!("Description for {slug}"),
        format!("Body for {slug}"),
        source.clone(),
    )
    .with_author("Test Author".to_owned())
    .with_published_at(
        Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0)
            .single()
            .expect("fixed timestamp is unambiguous"),
    )
    .with_keywords("alpha,beta".to_owned())
    .with_version_hash("hash-v1".to_owned())
}
