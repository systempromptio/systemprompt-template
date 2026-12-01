//! The questions' side of the live state: every question the open session
//! waits on is held by the docks once, with its options, its own-words
//! field where a question takes one, Answer and Skip. An answer or a skip
//! this window sent leaves the docks once the engine takes it, and comes
//! back with its cause when the engine no longer waits; a question answered
//! or timed out elsewhere leaves the docks. An answer in flight is the
//! question's phase.

use systemprompt_engine::run::{QuestionAsk, QuestionId};
use systemprompt_ui_views::docks::{AnswerPhase, DockRequest, PendingQuestion};

use super::approvals::ANSWER_LAPSED;
use super::{Effect, LiveApp};

// Why: the docks hold one own-words field per request; it is offered when
// any of the call's questions takes the person's own answer.
fn pending(ask: &QuestionAsk) -> PendingQuestion {
    let free_text = ask.questions.iter().any(|q| q.free_text);
    PendingQuestion::from_ask(ask, free_text)
}

impl LiveApp {
    // Why: a held question the engine no longer lists, with no answer of
    // this window's in flight, was settled elsewhere and leaves.
    pub(super) fn dock_questions(&mut self) {
        let Some(open) = self.open.as_ref() else {
            return;
        };
        let asks: Vec<PendingQuestion> = open.questions.iter().map(pending).collect();
        let gone: Vec<String> = self
            .dock
            .requests()
            .iter()
            .filter_map(|r| match r {
                DockRequest::Question(q)
                    if !q.phase.in_flight() && !asks.iter().any(|a| a.call == q.call) =>
                {
                    Some(q.call.clone())
                },
                _ => None,
            })
            .collect();
        for call in gone {
            // Why: discard-ok: a question leaves the docks whole; only an approval comes
            // back.
            let _left = self.dock.remove(&call);
        }
        for question in asks {
            // Why: discard-ok: false says the docks already hold the call.
            let _held = self.dock.push_question(question);
        }
    }

    fn question_id(&self, call: &str) -> Option<QuestionId> {
        self.open
            .as_ref()
            .and_then(|o| o.question(call))
            .map(|ask| ask.id.clone())
    }

    // Why: the docks have moved the question to Sending (the last answer
    // given) or Skipping (dismissed); that is when the engine is told.
    pub(super) fn send_answer(&mut self, call: &str) {
        let answers = self.dock.question(call).and_then(|q| match q.phase {
            AnswerPhase::Sending => Some(Some(q.answers())),
            AnswerPhase::Skipping => Some(None),
            AnswerPhase::Asking | AnswerPhase::Refused { .. } => None,
        });
        let Some(answers) = answers else {
            return;
        };
        let Some(question) = self.question_id(call) else {
            self.dock.refuse(call, ANSWER_LAPSED);
            return;
        };
        self.push(Effect::Answer {
            call: call.to_owned(),
            question,
            answers,
        });
    }

    // Why: once the engine takes the answer the question is no longer
    // waited on; it leaves the open session's list too, so the docks are
    // not asked it again before the engine's own word arrives.
    pub(super) fn answered(&mut self, call: &str, accepted: bool) {
        if !accepted {
            self.dock.refuse(call, ANSWER_LAPSED);
            return;
        }
        if let Some(open) = self.open.as_mut() {
            open.questions.retain(|ask| ask.call_id.as_str() != call);
        }
        // Why: discard-ok: a question leaves the docks whole; only an approval comes
        // back.
        let _left = self.dock.confirm(call);
    }

    // Why: answered or timed out somewhere this window did not answer it.
    pub(super) fn question_elsewhere(&mut self, call: &str) {
        if self.dock.question(call).is_none_or(|q| q.phase.in_flight()) {
            return;
        }
        // Why: discard-ok: a question leaves the docks whole; only an approval comes
        // back.
        let _left = self.dock.remove(call);
    }
}
