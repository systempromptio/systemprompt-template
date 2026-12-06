//! A refused Keep answered to the section: the write it carried, if any, is
//! put back, the Keep itself fails, and the reason is said in words on the
//! artifact's live line (a sign-in that ended, a chat with no context).

use systemprompt_ui_sections::artifact::{ArtifactAnswer, ArtifactAsked, ArtifactProblem, answer};
use systemprompt_ui_sections::row::RowRef;

use super::super::super::LiveApp;
use super::super::port::Port;
use super::broker::Refusal;
use super::refusal;
use super::requests::live_refused;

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
            asked: ArtifactAsked::Keep(row.clone()),
            problem,
        },
    );
    if refusal != Refusal::Withheld {
        live_refused(app, row, refusal::of(refusal));
    }
}
