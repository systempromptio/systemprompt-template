//! The credentials pane joined to the farm and the store: the held list read,
//! a secret saved and revoked through the farm client, and a credential
//! granted to a routine by naming it in the routine's definition.

use systemprompt_routines::credentials::{SecretValue, credential_refs};
use systemprompt_routines::farm::CredentialSave;
use systemprompt_routines::model::{RoutineCredential, RoutineCredentialKind};
use systemprompt_routines::store::LocalEdit;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::scheduled::credentials::{
    CredentialHealth, CredentialKind, CredentialsHost, CredentialsLoad, CredentialsPane,
    CredentialsRequest, GrantTarget, HeldCredential,
};
use systemprompt_ui_views::scheduled::form::CloudFarm;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::convert::grant;
use super::effect::{ScheduledEffect, ScheduledProblem};
use super::forms::{refresh_choices, toast};
use super::intents::{id_of, send_edit};
use super::words::ScheduledHostWords as W;

const fn kind_of(kind: RoutineCredentialKind) -> CredentialKind {
    match kind {
        RoutineCredentialKind::GitToken => CredentialKind::GitToken,
        RoutineCredentialKind::McpToken => CredentialKind::McpToken,
        RoutineCredentialKind::McpUrl => CredentialKind::McpUrl,
        RoutineCredentialKind::Generic => CredentialKind::Generic,
    }
}

const fn core_kind(kind: CredentialKind) -> RoutineCredentialKind {
    match kind {
        CredentialKind::GitToken => RoutineCredentialKind::GitToken,
        CredentialKind::McpToken => RoutineCredentialKind::McpToken,
        CredentialKind::McpUrl => RoutineCredentialKind::McpUrl,
        CredentialKind::Generic => RoutineCredentialKind::Generic,
    }
}

pub(super) fn held_kind(held: &RoutineCredential) -> CredentialKind {
    RoutineCredentialKind::parse(&held.kind).map_or(CredentialKind::Generic, kind_of)
}

fn grant_to(app: &mut LiveApp, credential: &RowRef, routine: &RowRef) {
    let kind = app
        .scheduled
        .held
        .iter()
        .find(|h| h.name == credential.0)
        .and_then(|h| RoutineCredentialKind::parse(&h.kind))
        .unwrap_or(RoutineCredentialKind::Generic);
    let (Some(stored), Some(id)) = (app.scheduled.stored(routine).cloned(), id_of(routine)) else {
        return;
    };
    match grant(&stored.definition, &credential.0, kind) {
        Ok(definition) => {
            send_edit(app, LocalEdit::Update { id, definition }, None);
        },
        Err(problem) => toast(app, W::CredentialNotChanged, problem),
    }
}

fn credentials_request(app: &mut LiveApp, request: CredentialsRequest) {
    match request {
        CredentialsRequest::Save {
            kind,
            name,
            secret,
            replace,
        } => {
            let save = CredentialSave {
                kind: core_kind(kind),
                name,
                value: SecretValue::new(secret.expose().to_owned()),
                replace,
            };
            app.push(Effect::Scheduled(ScheduledEffect::SaveCredential(save)));
        },
        CredentialsRequest::Revoke(at) => {
            app.push(Effect::Scheduled(ScheduledEffect::Revoke(at.0)));
        },
        CredentialsRequest::Grant {
            credential,
            routine,
        } => grant_to(app, &credential, &routine),
        CredentialsRequest::Retry => app.push(Effect::Scheduled(ScheduledEffect::Credentials)),
    }
}

// Why: the credentials the farm holds, drawn in the pane by name and kind
// and offered to the open form; a failure leaves the pane saying why.
pub(super) fn listed(app: &mut LiveApp, result: Result<Vec<RoutineCredential>, ScheduledProblem>) {
    let locale = app.locale;
    let rows = app.scheduled.rows();
    let store = app.scheduled.store.clone().unwrap_or_default();
    let s = &mut app.scheduled;
    match result {
        Ok(held) => {
            s.cloud = CloudFarm::Available;
            s.credentials.load = CredentialsLoad::Ready;
            s.credentials.items = held
                .iter()
                .map(|c| HeldCredential {
                    id: RowRef(c.name.clone()),
                    name: c.name.clone(),
                    kind: held_kind(c),
                    health: CredentialHealth::Ready,
                    managed: c.cloud,
                    used_by: store
                        .routines
                        .iter()
                        .filter(|r| {
                            credential_refs(&r.definition)
                                .iter()
                                .any(|n| n.name.as_str() == c.name)
                        })
                        .map(|r| r.definition.name.clone())
                        .collect(),
                })
                .collect();
            s.held = held;
        },
        Err(problem) => {
            let reason = problem.words().text(locale).to_owned();
            s.cloud = CloudFarm::Unavailable {
                reason: reason.clone(),
            };
            s.credentials.load = if problem == ScheduledProblem::Withheld {
                CredentialsLoad::Offline
            } else {
                CredentialsLoad::Failed { cause: reason }
            };
        },
    }
    s.credentials.routines = rows
        .into_iter()
        .map(|r| GrantTarget {
            id: r.id,
            name: r.name,
        })
        .collect();
    refresh_choices(app);
}

impl CredentialsHost for LiveApp {
    fn credentials_pane(&mut self) -> &mut CredentialsPane {
        &mut self.scheduled.credentials
    }

    fn credentials_request(&mut self, request: CredentialsRequest) {
        credentials_request(self, request);
    }
}
