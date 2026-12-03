//! What a press inside one session does: send the prompt, stop the turn,
//! pick an answer, reply to the question, decide a permission, fold a group.

use systemprompt_identifiers::engine::{PermissionId, QuestionId};
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::state::remote::{PhoneRemoteIntent, PhoneRemoteState, RemoteLink, RemoteQuestion};

impl PhoneRemoteState {
    #[must_use]
    pub fn can_drive(&self) -> bool {
        self.link == RemoteLink::Connected && self.session.is_some()
    }

    pub fn prompt(&mut self) {
        let text = self.draft.text.trim().to_owned();
        let Some(session) = self.session.as_ref().map(|s| s.row.id.clone()) else {
            return;
        };
        if text.is_empty() || !self.can_drive() {
            return;
        }
        self.draft = TextEdit::default();
        self.send(PhoneRemoteIntent::Prompt { session, text });
    }

    pub fn stop(&mut self) {
        if let Some(session) = self.session.as_ref().map(|s| s.row.id.clone()) {
            self.send(PhoneRemoteIntent::Stop(session));
        }
    }

    #[must_use]
    pub fn pending_question(&self) -> Option<&RemoteQuestion> {
        self.session
            .as_ref()
            .and_then(|s| s.questions.iter().find(|q| q.pending))
    }

    pub fn choose(&mut self, item: usize, label: String) {
        let multiple = self
            .pending_question()
            .and_then(|q| q.items.get(item))
            .is_some_and(|i| i.multiple);
        if self.chosen.len() <= item {
            self.chosen.resize(item + 1, Vec::new());
        }
        let picked = &mut self.chosen[item];
        if let Some(at) = picked.iter().position(|l| *l == label) {
            picked.remove(at);
        } else if multiple {
            picked.push(label);
        } else {
            *picked = vec![label];
        }
    }

    #[must_use]
    pub fn is_chosen(&self, item: usize, label: &str) -> bool {
        self.chosen
            .get(item)
            .is_some_and(|picked| picked.iter().any(|l| l == label))
    }

    // Why: each question answers with its picks; the typed reply joins the
    // first, as DynWork's form takes free text beside the options.
    pub fn answer(&mut self) {
        let Some(question) = self.pending_question().cloned() else {
            return;
        };
        let mut answers: Vec<Vec<String>> = (0..question.items.len())
            .map(|i| self.chosen.get(i).cloned().unwrap_or_default())
            .collect();
        let typed = self.reply.text.trim().to_owned();
        if !typed.is_empty()
            && let Some(first) = answers.first_mut()
        {
            first.push(typed);
        }
        if answers.iter().all(Vec::is_empty) {
            return;
        }
        self.reply = TextEdit::default();
        self.chosen.clear();
        self.send(PhoneRemoteIntent::Answer {
            question: question.id,
            answers,
        });
    }

    pub fn dismiss(&mut self, question: QuestionId) {
        self.chosen.clear();
        self.send(PhoneRemoteIntent::Dismiss(question));
    }

    pub fn decide(&mut self, permission: PermissionId, allow: bool) {
        self.send(PhoneRemoteIntent::Decide { permission, allow });
    }

    pub fn toggle_open(&mut self, key: String) {
        if let Some(at) = self.open.iter().position(|k| *k == key) {
            self.open.remove(at);
        } else {
            self.open.push(key);
        }
    }

    #[must_use]
    pub fn is_open(&self, key: &str) -> bool {
        self.open.iter().any(|k| k == key)
    }
}
