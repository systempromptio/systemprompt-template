//! What the routines extension answered, handed to the section: a read of
//! the store as its rows, the minute's tick, an edit kept or refused, a sync
//! pass, a run started and the credentials.

use systemprompt_routines::store::StoredRoutines;
use systemprompt_ui_sections::scheduled::{
    ScheduledAnswer, ScheduledAsked, ScheduledProblem, Ticket, answer,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::effect::ScheduledEvent;
use super::{credentials, forms, is_open, rows};

fn now_ms(app: &LiveApp) -> i64 {
    app.clock.now().timestamp_millis()
}

fn told(
    result: Result<ScheduledAnswer, ScheduledProblem>,
    asked: ScheduledAsked,
) -> ScheduledAnswer {
    result.unwrap_or_else(|problem| ScheduledAnswer::Refused { asked, problem })
}

fn read_store(app: &mut LiveApp, store: StoredRoutines) -> ScheduledAnswer {
    let now = now_ms(app);
    let source = &mut app.scheduled_source;
    source.now = now;
    source.store = Some(store);
    ScheduledAnswer::Rows(rows::rows(source, app.scheduled.locale))
}

// Why: the store's answer to an edit: the form's save names the routine it
// made or changed, any other edit is kept under its ticket.
fn edited(
    app: &mut LiveApp,
    ticket: Ticket,
    result: Result<(), ScheduledProblem>,
) -> ScheduledAnswer {
    let saved = app
        .scheduled_source
        .saving
        .take_if(|(saving, _)| *saving == ticket)
        .map(|(_, id)| id);
    let kept = result.map(|()| {
        saved.map_or(ScheduledAnswer::Kept(ticket), |id| ScheduledAnswer::Saved {
            ticket,
            id,
        })
    });
    told(kept, ScheduledAsked::Edit(ticket))
}

pub fn on_event(app: &mut LiveApp, event: ScheduledEvent) {
    let heard = match event {
        ScheduledEvent::Read(store) => read_store(app, *store),
        ScheduledEvent::Ticked => {
            app.scheduled_source.now = now_ms(app);
            ScheduledAnswer::Ticked {
                shown: is_open(app),
            }
        },
        ScheduledEvent::Edited { ticket, result } => edited(app, ticket, result),
        ScheduledEvent::Synced(result) => told(
            result.map(|offline| ScheduledAnswer::Synced { offline }),
            ScheduledAsked::Sync,
        ),
        ScheduledEvent::Launched { id, result } => {
            let at = RowRef(id.to_string());
            told(
                result.map(|()| ScheduledAnswer::Launched(at.clone())),
                ScheduledAsked::Run(at),
            )
        },
        ScheduledEvent::Credentials(result) => told(
            result.map(|held| {
                ScheduledAnswer::Credentials(credentials::held_rows(&app.scheduled_source, &held))
            }),
            ScheduledAsked::Credentials,
        ),
        ScheduledEvent::CredentialSaved(result) => told(
            result.map(|()| ScheduledAnswer::CredentialSaved),
            ScheduledAsked::SaveCredential,
        ),
        ScheduledEvent::Revoked(result) => told(
            result.map(|()| ScheduledAnswer::Revoked),
            ScheduledAsked::Revoke,
        ),
    };
    answer(app, heard);
    forms::toast_notice(app);
}
