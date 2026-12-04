//! What the share panel owes an answer and a keystroke: a read the
//! instance refused this session shuts the panel with its reason, a link it
//! refused is told in place, and what is typed in the invite field asks the
//! directory for people.

use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_ui_views::components::mention_field::{MentionState, typing};
use systemprompt_ui_views::drive::share::ShareOffer;

use super::super::super::destinations::drive::DriveProblem;
use super::super::super::{Effect, LiveApp};
use super::super::actions::{DriveAnswer, DriveRequest};
use super::super::port::problem;
use super::share::offer;

// Why: the fewest characters a people search is sent for.
const QUERY_MIN: usize = 2;

const fn refusal(problem: DriveProblem) -> bool {
    matches!(
        problem,
        DriveProblem::Failed(
            DriveFailure::Forbidden | DriveFailure::PersonOnly | DriveFailure::SuggestOnly
        )
    )
}

pub(super) fn heard(app: &mut LiveApp, answer: &DriveAnswer) {
    let ui = &mut app.drive.ui.share;
    match answer {
        DriveAnswer::Grants {
            id,
            result: Err(fault),
        }
        | DriveAnswer::Invites {
            id,
            result: Err(fault),
        }
        | DriveAnswer::PublicLinks {
            id,
            result: Err(fault),
        } if ui.document.as_ref() == Some(id) && refusal(*fault) => {
            ui.refused = Some(problem(*fault));
        },
        DriveAnswer::LinkMade {
            id,
            result: Err(fault),
        } if ui.document.as_ref() == Some(id) => {
            ui.link_shown = false;
            ui.link_refused = Some(problem(*fault));
        },
        DriveAnswer::LinkMade { result: Ok(_), .. } => ui.link_refused = None,
        _ => {},
    }
}

// Why: the word being typed: after an `@` the picker's query, otherwise
// the last word before the caret that is not a mention already.
fn query(invite: &MentionState) -> String {
    let caret = invite.edit.range().1;
    if let Some(typed) = typing(&invite.edit.text, caret) {
        return typed.query;
    }
    invite
        .edit
        .text
        .get(..caret)
        .and_then(|head| head.split_whitespace().next_back())
        .filter(|word| !word.starts_with('@'))
        .unwrap_or_default()
        .to_owned()
}

// Why: run after every handler (`runner::settle`): a new word of two or
// more characters in the invite field of a live panel reads the people the
// instance knows, once per word.
pub fn follow(app: &mut LiveApp) {
    let ui = &app.drive.ui.share;
    let Some(id) = ui
        .document
        .clone()
        .filter(|_| ui.open && ui.refused.is_none())
    else {
        return;
    };
    if offer(app, &id) != ShareOffer::Live {
        return;
    }
    let query = query(&app.drive.ui.share.invite);
    if query == app.drive.ui.share.searched {
        return;
    }
    app.drive.ui.share.searched.clone_from(&query);
    if query.chars().count() < QUERY_MIN {
        app.drive.actions.found.clear();
        return;
    }
    app.push(Effect::DriveAction(DriveRequest::FindPeople {
        query,
        document: Some(id),
    }));
}
