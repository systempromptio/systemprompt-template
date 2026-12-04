//! A document left while the instance still owed the session's last
//! changes: a refused leave is told in the browser's notice, and Retry joins
//! the document again and leaves it.

use systemprompt_drive::client::CollabJoinMode;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_sections::scheduled::InstanceFault;

use super::super::super::{Effect, LiveApp};
use super::{EditEffect, EditEvent, JoinRefusal, SectionProblem};

const fn join_problem(refusal: JoinRefusal) -> SectionProblem {
    SectionProblem::Instance(match refusal {
        JoinRefusal::Forbidden => InstanceFault::Forbidden,
        JoinRefusal::Unreachable => InstanceFault::Network,
        JoinRefusal::Failed => InstanceFault::Answer(None),
    })
}

fn left(app: &mut LiveApp, id: &DocumentId, result: Result<(), SectionProblem>) {
    let edit = &mut app.drive.ui.edit;
    if edit.leaving.as_ref() != Some(id) {
        return;
    }
    edit.leaving = None;
    if let Err(problem) = result {
        edit.unsaved = Some((id.clone(), problem));
    }
}

// Why: true when the event is this module's: a leave answered, or the join
// a Retry asked for while the document is not open for editing.
pub(super) fn heard(app: &mut LiveApp, event: &EditEvent) -> bool {
    match event {
        EditEvent::Left { id, result } => {
            left(app, id, *result);
            true
        },
        EditEvent::Joined { id, result, .. } if app.drive.ui.edit.retrying.as_ref() == Some(id) => {
            let edit = &mut app.drive.ui.edit;
            edit.retrying = None;
            if edit.live.as_ref().is_some_and(|live| &live.id == id) {
                return false;
            }
            match result {
                Ok(joined) => {
                    edit.leaving = Some(id.clone());
                    let session = joined.session_id.clone();
                    app.push(Effect::DriveEdit(EditEffect::Leave {
                        id: id.clone(),
                        session,
                    }));
                },
                Err(refusal) => edit.unsaved = Some((id.clone(), join_problem(*refusal))),
            }
            true
        },
        _ => false,
    }
}

pub fn retry(app: &mut LiveApp) {
    let Some((id, _)) = app.drive.ui.edit.unsaved.take() else {
        return;
    };
    let edit = &mut app.drive.ui.edit;
    edit.retrying = Some(id.clone());
    // Why: the retry's join is matched by `retrying`, not by a session.
    let generation = edit.generations;
    app.push(Effect::DriveEdit(EditEffect::Join {
        id,
        mode: CollabJoinMode::Edit,
        generation,
    }));
}
