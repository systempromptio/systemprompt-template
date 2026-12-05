//! The Brain's requests against the client's brain: opened and watched on the
//! first request, then each request carried out as the client's own action.
//!
//! What the client reads comes back through the watch; what a change did is
//! read from the client once its action has finished, and answered to the
//! section as done or as the problem its page says.

use std::sync::{Arc, Mutex};

use chrono::Utc;
use systemprompt_mobile::{
    Brain, BrainAction, BrainState as ClientBrain, MobileError, WriteOutcome,
};
use systemprompt_screens::brain::{ActionOutcome, DecisionOutcome};
use systemprompt_ui_sections::brain::{BrainAnswer, BrainProblem, BrainRequest, Done};
use systemprompt_ui_sections::row::RowRef;

use super::{Inner, Update, locked};
use crate::bind::brain::{
    action, answers, decision, entered, error_problem, fact_id, failure_problem, fields, filter,
    proposal_id,
};

// Why: no feature of the manifest admits the Brain, so its surface is
// opened by the first request, and kept for the session.
async fn opened(inner: &Arc<Inner>) -> Result<Arc<Brain>, MobileError> {
    let held = inner.surfaces().brain.clone();
    if let Some(held) = held {
        return Ok(held);
    }
    let brain = inner.app.brain()?;
    let sink = Arc::downgrade(inner);
    let last: Mutex<Option<ClientBrain>> = Mutex::new(None);
    let watch = brain
        .watch(move |next| {
            let Some(inner) = sink.upgrade() else {
                return;
            };
            let heard = answers(locked(&last).as_ref(), &next, Utc::now());
            *locked(&last) = Some(next);
            for answer in heard {
                inner.push(Update::Brain(Box::new(answer)));
            }
        })
        .await?;
    inner.hold(watch);
    inner.surfaces().brain = Some(Arc::clone(&brain));
    Ok(brain)
}

// Why: a write the client did not take up (the fact closed or changed
// under it) left no outcome of its own.
fn written(brain: &Brain) -> Result<Done, BrainProblem> {
    match brain.state().write {
        Some(WriteOutcome::Entered(_)) => Ok(Done::Entered),
        Some(WriteOutcome::Edited(_)) => Ok(Done::Edited),
        Some(WriteOutcome::Erased(id)) => Ok(Done::Erased(RowRef(id.to_string()))),
        Some(WriteOutcome::Failed(failure)) => Err(failure_problem(failure)),
        None => Err(BrainProblem::Conflict),
    }
}

async fn carry(inner: &Arc<Inner>, request: BrainRequest) -> Result<Option<Done>, BrainProblem> {
    let brain = opened(inner).await.map_err(|e| error_problem(&e))?;
    let run =
        |action: BrainAction| async { brain.act(action).await.map_err(|e| error_problem(&e)) };
    match request {
        BrainRequest::Read => run(BrainAction::Refresh).await.map(|()| None),
        BrainRequest::Narrow(wanted) => {
            run(BrainAction::Filter(filter(&wanted)?)).await?;
            Ok(None)
        },
        BrainRequest::More => run(BrainAction::More).await.map(|()| None),
        BrainRequest::Open(at) => run(BrainAction::Open(fact_id(&at)?)).await.map(|()| None),
        BrainRequest::Close => run(BrainAction::Close).await.map(|()| None),
        BrainRequest::Act { act, reason, .. } => {
            let sent = action(act);
            run(BrainAction::Fact {
                action: sent,
                reason,
            })
            .await?;
            match brain.state().detail.and_then(|detail| detail.outcome) {
                Some(ActionOutcome::Done(_)) => Ok(Some(Done::Acted(act))),
                Some(ActionOutcome::Failed(_, failure)) => Err(failure_problem(failure)),
                None => Err(BrainProblem::Conflict),
            }
        },
        BrainRequest::Enter(draft) => {
            run(BrainAction::Enter(entered(&draft)?)).await?;
            written(&brain).map(Some)
        },
        BrainRequest::Edit { fields: lines, .. } => {
            run(BrainAction::EditFields(fields(&lines))).await?;
            written(&brain).map(Some)
        },
        BrainRequest::Erase(_) => {
            run(BrainAction::Erase).await?;
            written(&brain).map(Some)
        },
        BrainRequest::Decide { proposal, verdict } => {
            let proposal = proposal_id(&proposal)?;
            run(BrainAction::Decide {
                proposal,
                decision: decision(verdict),
            })
            .await?;
            match brain.state().proposals.outcome {
                Some(DecisionOutcome::Done(_)) => Ok(Some(Done::Decided(verdict))),
                Some(DecisionOutcome::Failed(_, failure)) => Err(failure_problem(failure)),
                None => Err(BrainProblem::Conflict),
            }
        },
    }
}

pub(super) async fn run(inner: &Arc<Inner>, request: BrainRequest) {
    let asked = request.asked();
    let answer = match (carry(inner, request).await, asked) {
        (Ok(Some(done)), _) => BrainAnswer::Done(done),
        (Err(problem), Some(asked)) => BrainAnswer::Refused { asked, problem },
        (Ok(None), _) | (Err(_), None) => return,
    };
    inner.push(Update::Brain(Box::new(answer)));
}
