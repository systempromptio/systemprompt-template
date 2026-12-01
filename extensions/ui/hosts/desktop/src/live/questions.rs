//! The question dock's side of the live state: every question the open
//! session waits on is in the dock once, with its options, its own-words
//! field where a question takes one, Answer and Skip. An answer or a skip
//! this window sent leaves the dock once the engine takes it, and comes back
//! with its cause when the engine no longer waits; a question answered or
//! timed out elsewhere leaves the dock.

use systemprompt_engine::run::{QuestionAsk, QuestionId};
use systemprompt_ui_views::docks::{AnswerPhase, DockRequest, PendingQuestion};

use super::approvals::ANSWER_LAPSED;
use super::{Effect, LiveApp};

// Why: the dock holds one own-words field per request; it is offered when
// any of the call's questions takes the person's own answer.
fn pending(ask: &QuestionAsk) -> PendingQuestion {
    let free_text = ask.questions.iter().any(|q| q.free_text);
    PendingQuestion::from_ask(ask, free_text)
}

impl LiveApp {
    pub(super) fn dock_questions(&mut self) {
        let Some(open) = self.open.as_ref() else {
            return;
        };
        for ask in &open.questions {
            let call = ask.call_id.as_str().to_owned();
            if self.docked.insert(call) {
                self.dock.push_question(pending(ask));
            }
        }
    }

    fn question_id(&self, call: &str) -> Option<QuestionId> {
        self.open
            .as_ref()
            .and_then(|o| o.question(call))
            .map(|ask| ask.id.clone())
    }

    // Why: the dock has moved the question to Sending (the last answer
    // given) or Skipping (dismissed); that is when the engine is told.
    pub(super) fn send_answer(&mut self, call: &str) {
        let answers = self.dock.requests.iter().find_map(|r| match r {
            DockRequest::Question(q) if q.call == call => match q.phase {
                AnswerPhase::Sending => Some(Some(q.answers())),
                AnswerPhase::Skipping => Some(None),
                AnswerPhase::Asking | AnswerPhase::Refused { .. } => None,
            },
            _ => None,
        });
        let Some(answers) = answers else {
            return;
        };
        let Some(question) = self.question_id(call) else {
            self.dock.refuse(call, ANSWER_LAPSED);
            return;
        };
        self.answering.insert(call.to_owned());
        self.push(Effect::Answer {
            call: call.to_owned(),
            question,
            answers,
        });
    }

    pub(super) fn answered(&mut self, call: &str, accepted: bool) {
        self.answering.remove(call);
        if !accepted {
            self.dock.refuse(call, ANSWER_LAPSED);
            return;
        }
        self.docked.remove(call);
        // Why: discard-ok: a question leaves the dock whole; only an approval comes
        // back.
        let _left = self.dock.confirm(call);
    }

    // Why: answered or timed out somewhere this window did not answer it.
    pub(super) fn question_elsewhere(&mut self, call: &str) {
        if self.answering.contains(call) || !self.docked.remove(call) {
            return;
        }
        // Why: discard-ok: a question leaves the dock whole; only an approval comes
        // back.
        let _left = self.dock.confirm(call);
    }
}
