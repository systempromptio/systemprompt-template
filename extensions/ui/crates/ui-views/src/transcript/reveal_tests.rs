//! The row key for an artifact is found, and unknown ids answer nothing.

use systemprompt_models::session::ArtifactKind;

use super::{RowRef, artifact_row_key};
use crate::transcript::{Row, RowKind, TranscriptState};

fn state() -> TranscriptState {
    let mut state = TranscriptState::default();
    state.rows.rows = vec![
        Row {
            key: "part-1".to_owned(),
            kind: RowKind::Compacted,
        },
        Row {
            key: "part-2".to_owned(),
            kind: RowKind::Artifact {
                id: "art_1".to_owned(),
                title: "Revenue".to_owned(),
                kind: ArtifactKind::Table,
                version: 1,
            },
        },
    ];
    state
}

#[test]
fn the_key_is_found_for_an_artifact_row() {
    let found = artifact_row_key(&state(), &RowRef("art_1".to_owned()));
    assert_eq!(found.as_deref(), Some("part-2"));
}

#[test]
fn an_unknown_id_has_no_key() {
    assert_eq!(artifact_row_key(&state(), &RowRef("nope".to_owned())), None);
}
