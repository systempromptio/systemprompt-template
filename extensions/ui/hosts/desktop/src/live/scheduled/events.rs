//! How Scheduled takes in what the routines extension answers: a read of
//! the store, the minute's tick, an edit kept or refused (put back with its
//! failure named), a sync pass, a cloud run started and the credentials.

use chrono::Utc;
use systemprompt_ui_views::scheduled::credentials::CredentialsHost;

use super::super::{Effect, LiveApp};
use super::credentials::listed;
use super::effect::{ScheduledEffect, ScheduledEvent, ScheduledProblem};
use super::forms::{saved, toast};
use super::intents::read;
use super::words::ScheduledHostWords as W;
use super::{ScheduledPage, is_open};

fn now_ms() -> i64 {
    Utc::now().timestamp_millis()
}

fn read_store(app: &mut LiveApp, store: systemprompt_routines::store::StoredRoutines) {
    let s = &mut app.scheduled;
    s.now = now_ms();
    s.optimism.retain(|o| !o.settled);
    s.store = Some(store);
    let rows = s.rows();
    s.selected.retain(|at| rows.iter().any(|r| &r.id == at));
    if let ScheduledPage::Detail(at) = &s.page
        && s.stored(at).is_none()
    {
        s.page = ScheduledPage::List;
    }
}

fn ticked(app: &mut LiveApp) {
    app.scheduled.watching = false;
    app.scheduled.now = now_ms();
    if is_open(app) {
        read(app);
    }
}

fn edited(app: &mut LiveApp, ticket: u64, result: Result<(), ScheduledProblem>) {
    if app
        .scheduled
        .saving
        .as_ref()
        .is_some_and(|(t, _)| *t == ticket)
    {
        saved(app, result);
        app.push(Effect::Scheduled(ScheduledEffect::Read));
        return;
    }
    match result {
        Ok(()) => {
            for o in app
                .scheduled
                .optimism
                .iter_mut()
                .filter(|o| o.ticket == ticket)
            {
                o.settled = true;
            }
        },
        Err(problem) => {
            app.scheduled.optimism.retain(|o| o.ticket != ticket);
            toast(app, W::NotChanged, problem);
        },
    }
    app.push(Effect::Scheduled(ScheduledEffect::Read));
}

fn synced(app: &mut LiveApp, result: Result<bool, ScheduledProblem>) {
    match result {
        Ok(offline) => {
            app.scheduled.offline = offline;
            app.scheduled.failed = None;
        },
        Err(problem) => app.scheduled.failed = Some(problem),
    }
    app.push(Effect::Scheduled(ScheduledEffect::Read));
}

fn launched(app: &mut LiveApp, result: Result<(), ScheduledProblem>) {
    app.scheduled.launching = None;
    match result {
        Ok(()) => app.push(Effect::Scheduled(ScheduledEffect::Read)),
        Err(problem) => toast(app, W::NotRun, problem),
    }
}

pub fn on_event(app: &mut LiveApp, event: ScheduledEvent) {
    match event {
        ScheduledEvent::Read(store) => read_store(app, *store),
        ScheduledEvent::Ticked => ticked(app),
        ScheduledEvent::Edited { ticket, result } => edited(app, ticket, result),
        ScheduledEvent::Synced(result) => synced(app, result),
        ScheduledEvent::Launched { result, .. } => launched(app, result),
        ScheduledEvent::Credentials(result) => listed(app, result),
        ScheduledEvent::CredentialSaved(result) => {
            let words = result.err().map(|p| {
                systemprompt_ui_views::components::locale::Catalogue::text(p.words(), app.locale)
                    .to_owned()
            });
            let done = words.is_none();
            app.credentials_pane().finish_save(words);
            if done {
                app.push(Effect::Scheduled(ScheduledEffect::Credentials));
            }
        },
        ScheduledEvent::Revoked(result) => {
            if let Err(problem) = result {
                toast(app, W::CredentialNotChanged, problem);
            }
            app.push(Effect::Scheduled(ScheduledEffect::Credentials));
        },
    }
}
