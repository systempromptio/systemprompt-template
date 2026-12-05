//! Which transcript row holds an artifact, so the host can scroll to it.

use super::RowRef;
use super::rows::RowKind;
use super::state::TranscriptState;

/// The key of the row whose inline block draws the artifact `id`, or `None`
/// when no row does (a kept document that is not in this conversation).
#[must_use]
pub fn artifact_row_key(state: &TranscriptState, id: &RowRef) -> Option<String> {
    state
        .rows
        .rows
        .iter()
        .find(|row| matches!(&row.kind, RowKind::Artifact { id: held, .. } if *held == id.0))
        .map(|row| row.key.clone())
}
