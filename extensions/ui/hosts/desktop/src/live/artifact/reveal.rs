//! Reveal: bring an artifact's row into view in the transcript. The section
//! has already expanded the block, so the host only scrolls to its row.

use systemprompt_ui_sections::artifact::{ArtifactAnswer, ArtifactAsked, ArtifactProblem, answer};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::transcript::artifact_row_key;

use super::super::{Effect, LiveApp};
use super::port::Port;

pub(crate) fn reveal(app: &mut LiveApp, id: &RowRef) {
    if let Some(key) = artifact_row_key(&app.transcript, id) {
        app.push(Effect::RevealRow(key));
        return;
    }
    answer(
        &mut Port(app),
        ArtifactAnswer::Refused {
            asked: ArtifactAsked::Open,
            problem: ArtifactProblem::Withheld,
        },
    );
}

#[cfg(test)]
mod tests {
    use systemprompt_models::session::ArtifactKind;
    use systemprompt_ui_views::transcript::{Row, RowKind};

    use super::*;

    fn app_with_row() -> LiveApp {
        let mut app = crate::live::tests::signed_in();
        app.transcript.rows.rows.push(Row {
            key: "part-9".to_owned(),
            kind: RowKind::Artifact {
                id: "art_9".to_owned(),
                title: "Revenue".to_owned(),
                kind: ArtifactKind::Table,
                version: 1,
            },
        });
        app
    }

    #[test]
    fn a_known_row_is_scrolled_to() {
        let mut app = app_with_row();
        reveal(&mut app, &RowRef("art_9".to_owned()));
        let key = app.take_effects().into_iter().find_map(|e| match e {
            Effect::RevealRow(key) => Some(key),
            _ => None,
        });
        assert_eq!(key.as_deref(), Some("part-9"));
    }

    #[test]
    fn an_unknown_row_is_withheld() {
        let mut app = app_with_row();
        reveal(&mut app, &RowRef("nope".to_owned()));
        assert!(
            !app.take_effects()
                .iter()
                .any(|e| matches!(e, Effect::RevealRow(_)))
        );
    }
}
