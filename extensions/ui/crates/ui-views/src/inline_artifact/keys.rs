//! The keys of an inline artifact's parts and of the conversation's artifact
//! count, so tests and the tour find each one.

pub const INLINE_KEY: &str = "inline-artifact";
pub const ARTIFACTS_COUNT_KEY: &str = "artifacts-count";
pub const ARTIFACTS_LIST_KEY: &str = "artifacts-list";

#[must_use]
pub fn block_key(id: &str) -> String {
    format!("{INLINE_KEY}-{id}")
}

// Why: a part of a block: `-head`, `-title`, `-kind`, `-version`,
// `-toggle`, `-open`, `-copy`, `-filter`, `-body`, `-fade`, `-expand`,
// `-submit`, `-problem`, `-skeleton`, `-retry`, `-copied`.
#[must_use]
pub fn part_key(id: &str, part: &str) -> String {
    format!("{INLINE_KEY}-{id}-{part}")
}

#[must_use]
pub fn sort_key(id: &str, column: &str) -> String {
    part_key(id, &format!("sort-{column}"))
}

#[must_use]
pub fn field_key(id: &str, field: &str) -> String {
    part_key(id, &format!("field-{field}"))
}

#[must_use]
pub fn list_row_key(id: &str) -> String {
    format!("{ARTIFACTS_LIST_KEY}-{id}")
}

// Why: an earlier version's part of the same artifact draws its head only,
// under a base of its own so its keys never meet the latest block's.
#[must_use]
pub fn version_base(id: &str, version: u32) -> String {
    format!("{id}-v{version}")
}
