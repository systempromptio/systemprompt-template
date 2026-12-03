//! The credentials pane's intents and how the pane moves with each.
//!
//! What a press or a key in the credentials pane asks for, how the pane
//! moves with it, and what the host is asked to do. The secret leaves its
//! field as it is sent: whatever happens next, the pane keeps no copy.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::{CredentialKind, CredentialsAsk, CredentialsLoad, CredentialsPane, SecretValue};
use super::rules::{CredentialField, CredentialProblem, Existing, credential_problems, existing};
use crate::row::RowRef;

/// A change the person asks of the credentials pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialsIntent {
    OpenAdd,
    CloseAdd,
    PickKind(CredentialKind),
    Save,
    ConfirmReplace,
    Revoke(RowRef),
    ConfirmRevoke,
    Renew(RowRef),
    OpenGrant(RowRef),
    GrantTo(RowRef),
    Dismiss,
    Retry,
}

/// What the pane asks the host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialsRequest {
    Save {
        kind: CredentialKind,
        name: String,
        secret: SecretValue,
        replace: bool,
    },
    Revoke(RowRef),
    Grant {
        credential: RowRef,
        routine: RowRef,
    },
    Retry,
}

/// What a host does for the credentials pane: lend its state and carry out a
/// request.
pub trait CredentialsHost: 'static {
    fn credentials_pane(&mut self) -> &mut CredentialsPane;
    fn credentials_request(&mut self, request: CredentialsRequest);
}

pub fn credentials_dispatch<S: CredentialsHost>(s: &mut S, intent: CredentialsIntent) {
    if let Some(request) = s.credentials_pane().update(intent) {
        s.credentials_request(request);
    }
}

impl CredentialsPane {
    // Why: the problems shown now: after a save was tried each field is
    // checked again as it changes, and a name held as another kind says so.
    #[must_use]
    pub fn problems(&self) -> Vec<(CredentialField, CredentialProblem)> {
        if !self.attempted {
            return Vec::new();
        }
        let name = self.label.text.trim();
        let mut found = credential_problems(self.kind, name, &self.secret.text);
        if let Existing::Other(c) = existing(&self.items, name, self.kind) {
            found.push((
                CredentialField::Name,
                CredentialProblem::ExistsOther {
                    name: c.name,
                    kind: c.kind,
                },
            ));
        }
        found
    }

    pub fn update(&mut self, intent: CredentialsIntent) -> Option<CredentialsRequest> {
        if self.saving && intent != CredentialsIntent::Retry {
            return None;
        }
        match intent {
            CredentialsIntent::OpenAdd => self.open_add(None),
            CredentialsIntent::CloseAdd => self.close_add(),
            CredentialsIntent::PickKind(kind) => self.kind = kind,
            CredentialsIntent::Save => return self.save(false),
            CredentialsIntent::ConfirmReplace => {
                self.ask = None;
                return self.save(true);
            },
            CredentialsIntent::Revoke(id) => self.ask_about(id, CredentialsAsk::Revoke),
            CredentialsIntent::ConfirmRevoke => {
                if let Some(CredentialsAsk::Revoke(id)) = self.ask.take() {
                    return Some(CredentialsRequest::Revoke(id));
                }
            },
            CredentialsIntent::Renew(id) => self.open_add(Some(id)),
            CredentialsIntent::OpenGrant(id) => self.ask_about(id, CredentialsAsk::Grant),
            CredentialsIntent::GrantTo(routine) => return self.grant(routine),
            CredentialsIntent::Dismiss => self.ask = None,
            CredentialsIntent::Retry => return Some(CredentialsRequest::Retry),
        }
        None
    }

    fn ask_about(&mut self, id: RowRef, ask: fn(RowRef) -> CredentialsAsk) {
        if self.find(&id).is_some_and(|c| !c.managed) {
            self.ask = Some(ask(id));
        }
    }

    fn grant(&mut self, routine: RowRef) -> Option<CredentialsRequest> {
        let Some(CredentialsAsk::Grant(credential)) = self.ask.take() else {
            return None;
        };
        self.routines
            .iter()
            .any(|r| r.id == routine)
            .then_some(CredentialsRequest::Grant {
                credential,
                routine,
            })
    }

    fn open_add(&mut self, renew: Option<RowRef>) {
        self.adding = true;
        self.attempted = false;
        self.fault = None;
        if let Some(held) = renew.and_then(|id| self.find(&id).cloned()) {
            self.kind = held.kind;
            self.label = TextEdit::new(&held.name);
        }
    }

    fn close_add(&mut self) {
        self.adding = false;
        self.attempted = false;
        self.label = TextEdit::default();
        self.secret = TextEdit::default();
    }

    fn save(&mut self, confirmed: bool) -> Option<CredentialsRequest> {
        if self.load != CredentialsLoad::Ready {
            return None;
        }
        self.attempted = true;
        self.fault = None;
        if !self.problems().is_empty() {
            return None;
        }
        let name = self.label.text.trim().to_owned();
        let replace = match existing(&self.items, &name, self.kind) {
            Existing::Replace(held) if !confirmed => {
                self.ask = Some(CredentialsAsk::Replace(held.id));
                return None;
            },
            Existing::Replace(_) => true,
            Existing::New | Existing::Other(_) => false,
        };
        self.saving = true;
        let secret = SecretValue::new(std::mem::take(&mut self.secret.text));
        self.secret = TextEdit::default();
        Some(CredentialsRequest::Save {
            kind: self.kind,
            name,
            secret,
            replace,
        })
    }

    // Why: the host's answer to a save. Done closes the form; refused keeps
    // the name to fix and asks for the secret again, which was not kept.
    pub fn finish_save(&mut self, refused: Option<String>) {
        self.saving = false;
        match refused {
            Some(cause) => self.fault = Some(cause),
            None => self.close_add(),
        }
    }
}
