//! The credentials pane joined to the farm and the store: the farm's held
//! list read as the pane's rows, and a credential granted to a routine by
//! naming it in the routine's definition.

use systemprompt_routines::credentials::credential_refs;
use systemprompt_routines::model::{RoutineCredential, RoutineCredentialKind};
use systemprompt_routines::store::LocalEdit;
use systemprompt_ui_sections::scheduled::{ScheduledAsked, Ticket};
use systemprompt_ui_views::scheduled::credentials::{
    CredentialHealth, CredentialKind, HeldCredential,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::ScheduledSource;
use super::convert::grant;
use super::intents::{id_of, send};
use super::port::refuse;

const fn kind_of(kind: RoutineCredentialKind) -> CredentialKind {
    match kind {
        RoutineCredentialKind::GitToken => CredentialKind::GitToken,
        RoutineCredentialKind::McpToken => CredentialKind::McpToken,
        RoutineCredentialKind::McpUrl => CredentialKind::McpUrl,
        RoutineCredentialKind::Generic => CredentialKind::Generic,
    }
}

pub(super) const fn core_kind(kind: CredentialKind) -> RoutineCredentialKind {
    match kind {
        CredentialKind::GitToken => RoutineCredentialKind::GitToken,
        CredentialKind::McpToken => RoutineCredentialKind::McpToken,
        CredentialKind::McpUrl => RoutineCredentialKind::McpUrl,
        CredentialKind::Generic => RoutineCredentialKind::Generic,
    }
}

fn held_kind(held: &RoutineCredential) -> CredentialKind {
    RoutineCredentialKind::parse(&held.kind).map_or(CredentialKind::Generic, kind_of)
}

// Why: a credential granted is one more edit of its routine; a kind the
// definition cannot name here is refused with its reason.
pub(super) fn grant_to(app: &mut LiveApp, ticket: Ticket, credential: &RowRef, routine: &RowRef) {
    let kind = app
        .scheduled
        .credentials
        .find(credential)
        .map_or(RoutineCredentialKind::Generic, |held| core_kind(held.kind));
    let stored = app.scheduled_source.stored(routine).cloned();
    let (Some(stored), Some(id)) = (stored, id_of(routine)) else {
        return;
    };
    match grant(&stored.definition, &credential.0, kind) {
        Ok(definition) => send(app, ticket, LocalEdit::Update { id, definition }),
        Err(problem) => refuse(app, ScheduledAsked::Grant, problem),
    }
}

// Why: the credentials the farm holds, by name and kind and never by value,
// each with the routines of the store that name it.
pub(super) fn held_rows(
    source: &ScheduledSource,
    held: &[RoutineCredential],
) -> Vec<HeldCredential> {
    let routines = source.store.as_ref().map_or(&[][..], |s| &s.routines[..]);
    held.iter()
        .map(|c| HeldCredential {
            id: RowRef(c.name.clone()),
            name: c.name.clone(),
            kind: held_kind(c),
            health: CredentialHealth::Ready,
            managed: c.cloud,
            used_by: routines
                .iter()
                .filter(|r| {
                    credential_refs(&r.definition)
                        .iter()
                        .any(|n| n.name.as_str() == c.name)
                })
                .map(|r| r.definition.name.clone())
                .collect(),
        })
        .collect()
}
