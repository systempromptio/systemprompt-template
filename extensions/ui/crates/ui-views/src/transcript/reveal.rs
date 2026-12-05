//! Which transcript row holds an artifact, so the host can scroll to it.

use super::RowRef;
use super::rows::RowKind;
use super::state::TranscriptState;

#[must_use]
pub fn artifact_row_key(state: &TranscriptState, id: &RowRef) -> Option<String> {
    state
        .rows
        .rows
        .iter()
        .find(|row| matches!(&row.kind, RowKind::Artifact { id: held, .. } if *held == id.0))
        .map(|row| row.key.clone())
}
