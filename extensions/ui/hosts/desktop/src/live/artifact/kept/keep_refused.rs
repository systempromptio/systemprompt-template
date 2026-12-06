//! A refused Keep answered to the section: the write it carried, if any, is
//! put back, and the Keep itself fails with the reason.

use systemprompt_ui_sections::artifact::{ArtifactAnswer, ArtifactAsked, ArtifactProblem, answer};
use systemprompt_ui_sections::row::RowRef;

use super::super::super::LiveApp;
use super::super::port::Port;
use super::broker::Refusal;

pub(super) fn refused(
    app: &mut LiveApp,
    row: RowRef,
    write_version: Option<u32>,
    refusal: Refusal,
) {
    let problem = if refusal == Refusal::Withheld {
        ArtifactProblem::Withheld
    } else {
        ArtifactProblem::Unwritable
    };
    if write_version.is_some() {
        answer(
            &mut Port(app),
            ArtifactAnswer::WriteRefused {
                id: row.clone(),
                problem,
                current_version: None,
            },
        );
    }
    answer(
        &mut Port(app),
        ArtifactAnswer::Refused {
            asked: ArtifactAsked::Keep(row),
            problem,
        },
    );
}
