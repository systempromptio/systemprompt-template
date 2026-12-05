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
// `-submit`, `-problem`, `-skeleton`, `-retry`, `-copied`, `-edit`,
// `-markdown-input`, `-save`, `-cancel`, `-saving`, `-saved`,
// `-edit-problem`, `-dismiss`, `-add-item`, `-add-row`, `-row-sheet`,
// `-versions`, `-preview-banner`, `-back-to-latest`, `-metrics`,
// `-dashboard`, `-image`.
#[must_use]
pub fn part_key(id: &str, part: &str) -> String {
    format!("{INLINE_KEY}-{id}-{part}")
}

// Why: a kept or live part: `-kept-keep`, `-kept-pin`,
// `-kept-open-in-drive`, `-kept-freshness`, `-kept-live-line`,
// `-kept-actions`, `-kept-action-<id>`.
#[must_use]
pub fn kept_key(base: &str, part: &str) -> String {
    part_key(base, &format!("kept-{part}"))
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
pub fn tick_key(id: &str, i: usize) -> String {
    part_key(id, &format!("tick-{i}"))
}

// Why: an item's row; its field's input is `<key>-input`, its Edit button
// `<key>-edit`.
#[must_use]
pub fn item_key(id: &str, i: usize) -> String {
    part_key(id, &format!("item-{i}"))
}

#[must_use]
pub fn remove_item_key(id: &str, i: usize) -> String {
    part_key(id, &format!("remove-item-{i}"))
}

// Why: a table cell by its source row; its field's input is `<key>-input`.
#[must_use]
pub fn cell_key(id: &str, row: usize, column: &str) -> String {
    part_key(id, &format!("cell-{row}-{column}"))
}

#[must_use]
pub fn row_edit_key(id: &str, row: usize) -> String {
    part_key(id, &format!("row-edit-{row}"))
}

#[must_use]
pub fn remove_row_key(id: &str, row: usize) -> String {
    part_key(id, &format!("remove-row-{row}"))
}

#[must_use]
pub fn version_row_key(id: &str, v: u32) -> String {
    part_key(id, &format!("version-{v}"))
}

#[must_use]
pub fn preview_key(id: &str, v: u32) -> String {
    part_key(id, &format!("preview-{v}"))
}

#[must_use]
pub fn restore_key(id: &str, v: u32) -> String {
    part_key(id, &format!("restore-{v}"))
}

#[must_use]
pub fn block_cell_key(id: &str, i: usize) -> String {
    part_key(id, &format!("block-{i}"))
}

#[must_use]
pub fn input_key(key: &str) -> String {
    format!("{key}-input")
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
