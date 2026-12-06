//! The desktop as Scheduled's host: the window lends the section's state,
//! and each request is carried out through the routines store, the farm or
//! the window's own pages. What the store already holds is answered at once;
//! the rest comes back as an event.

use systemprompt_device_members::routines::farm::CredentialSave;
use systemprompt_routines::credentials::SecretValue;
use systemprompt_routines::store::LocalEdit;
use systemprompt_ui_sections::scheduled::{
    ScheduledAnswer, ScheduledAsked, ScheduledPort, ScheduledProblem, ScheduledRequest,
    ScheduledState, Ticket, answer,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::credentials::{core_kind, grant_to};
use super::effect::ScheduledEffect;
use super::intents::{fresh_id, id_of, run_now, send};
use super::runs::RunsRoutine;
use super::{desks, forms, rows};

fn push(app: &mut LiveApp, effect: ScheduledEffect) {
    app.push(Effect::Scheduled(effect));
}

// Why: a change to one routine the store is asked to keep; a row whose key
// is not a routine's is refused as gone.
fn edit(
    app: &mut LiveApp,
    ticket: Ticket,
    at: &RowRef,
    build: impl FnOnce(&mut LiveApp, systemprompt_routines::model::RoutineId) -> Option<LocalEdit>,
) {
    let edit = id_of(at).and_then(|id| build(app, id));
    match edit {
        Some(edit) => send(app, ticket, edit),
        None => refuse(
            app,
            ScheduledAsked::Edit(ticket),
            ScheduledProblem::Detached,
        ),
    }
}

pub(super) fn refuse(app: &mut LiveApp, asked: ScheduledAsked, problem: ScheduledProblem) {
    answer(app, ScheduledAnswer::Refused { asked, problem });
}

fn detail(app: &mut LiveApp, at: &RowRef) {
    match rows::facts(&app.scheduled_source, at) {
        Some(facts) => answer(app, ScheduledAnswer::Detail(Box::new(facts))),
        None => refuse(app, ScheduledAsked::Detail, ScheduledProblem::Gone),
    }
}

fn carry(app: &mut LiveApp, request: ScheduledRequest) {
    match request {
        ScheduledRequest::Read => push(app, ScheduledEffect::Read),
        ScheduledRequest::Watch => push(app, ScheduledEffect::Watch),
        ScheduledRequest::Sync => push(app, ScheduledEffect::Sync),
        ScheduledRequest::Detail(at) => detail(app, &at),
        ScheduledRequest::Compose(at) => forms::compose(app, at),
        ScheduledRequest::SetEnabled { ticket, id, on } => edit(app, ticket, &id, |_, id| {
            Some(if on {
                LocalEdit::Resume { id }
            } else {
                LocalEdit::Pause { id }
            })
        }),
        ScheduledRequest::Delete { ticket, id } => {
            edit(app, ticket, &id, |_, id| Some(LocalEdit::Remove { id }));
        },
        ScheduledRequest::Duplicate { ticket, id, name } => edit(app, ticket, &id, |_, from| {
            fresh_id().map(|id| LocalEdit::Duplicate { from, id, name })
        }),
        ScheduledRequest::MoveHere { ticket, id } => edit(app, ticket, &id, |app, id| {
            let owner = app.scheduled_source.here.clone()?;
            Some(LocalEdit::MoveHere { id, owner })
        }),
        ScheduledRequest::Save {
            ticket,
            editing,
            draft,
        } => forms::save(app, ticket, editing.as_ref(), &draft),
        ScheduledRequest::RunNow(at) => run_now(app, &at),
        ScheduledRequest::ShowRuns(at) => {
            let store = app.scheduled_source.store.as_ref();
            let routine = id_of(&at).map(|id| RunsRoutine::of(store, id));
            desks::show_runs(app, routine);
        },
        ScheduledRequest::OpenRun(at) => desks::open_run(app, &at),
        ScheduledRequest::Credentials => push(app, ScheduledEffect::Credentials),
        ScheduledRequest::SaveCredential {
            kind,
            name,
            secret,
            replace,
        } => push(
            app,
            ScheduledEffect::SaveCredential(CredentialSave {
                kind: core_kind(kind),
                name,
                value: SecretValue::new(secret.expose().to_owned()),
                replace,
            }),
        ),
        ScheduledRequest::Revoke(at) => push(app, ScheduledEffect::Revoke(at.0)),
        ScheduledRequest::Grant {
            ticket,
            credential,
            routine,
        } => grant_to(app, ticket, &credential, &routine),
    }
}

impl ScheduledPort for LiveApp {
    fn scheduled(&mut self) -> &mut ScheduledState {
        &mut self.scheduled
    }

    // Why: a change that did not go through is a toast on the desktop, so
    // the section's notice is taken as soon as a request has left one.
    fn request(&mut self, request: ScheduledRequest) {
        carry(self, request);
        forms::toast_notice(self);
    }
}
