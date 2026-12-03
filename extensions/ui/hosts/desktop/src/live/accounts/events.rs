//! What the window takes in for its instances: the services' answers, the
//! accounts as they change and the sync's word on the active instance.

use chrono::Utc;
use systemprompt_device::accounts::ProbeResult;
use systemprompt_device::view::SignInOutcome;
use systemprompt_harness::client::instances::{
    InstanceHealth, LapseReason, LapseRecord, reconnect_failure,
};
use systemprompt_harness::client::screen::governance::SyncFailure;
use systemprompt_harness::client::screen::sidebar::SessionList;

use super::super::{Admissions, Effect, LiveApp, Page};
use super::model::{ended, expiry_until};
use super::{InstancesEffect, InstancesEvent, add, choose};
use systemprompt_device::protocol::ids::AccountId;

// Why: the sessions, the models, the destinations and the open conversation
// were read from the instance left behind; each is read again from the one
// now active, as a first sign-in reads them.
fn reread(app: &mut LiveApp) {
    app.open = None;
    app.page = Page::Home;
    app.sessions = SessionList::default();
    app.statuses.clear();
    app.expanded.clear();
    app.opened.retain(|_| false);
    app.models.clear();
    app.models_loaded = false;
    app.admissions = Admissions::default();
    app.instances.dismissed = None;
    app.signed_in();
}

// Why: run as each accounts snapshot lands: the ledger follows the store,
// is read once there is an instance to arrange, and a change of the active
// instance while signed in re-reads everything per instance.
pub fn follow_accounts(app: &mut LiveApp) {
    let accounts = app.accounts.accounts.clone();
    app.instances.ledger.reconcile(&accounts);
    if !app.instances.requested && !accounts.is_empty() {
        app.instances.requested = true;
        app.push(Effect::Instances(InstancesEffect::Load));
    }
    super::launch_floor::follow(app);
    let active = app.accounts.active.clone();
    let was = std::mem::replace(&mut app.instances.last_active, active.clone());
    if was.is_some() && active.is_some() && was != active && app.live && app.gate.is_none() {
        reread(app);
    }
}

// Why: a credential the active instance refuses is recorded as a lapse,
// which the banner names until a sign-in again clears it.
pub fn sync_heard(app: &mut LiveApp) {
    choose::finalized(app);
    if app.instance_down() != Some(SyncFailure::Refused) {
        return;
    }
    let Some(id) = app.accounts.active.clone() else {
        return;
    };
    if app
        .instances
        .ledger
        .entry(&id)
        .is_some_and(|e| e.lapse.is_some())
    {
        return;
    }
    app.instances.dismissed = None;
    let record = LapseRecord {
        reason: LapseReason::Revoked,
        at: Utc::now(),
        kept: true,
        was_active: true,
    };
    app.edit_ledger(|l| l.lapse(&id, record));
}

fn signed_in_again(app: &mut LiveApp, id: &AccountId, outcome: SignInOutcome) {
    let desk = &mut app.instances;
    desk.busy = None;
    desk.reconnecting = None;
    if outcome == SignInOutcome::SignedIn {
        desk.outcome = None;
        desk.dismissed = None;
        desk.seen.person.remove(id);
        if desk.renewing {
            desk.renewing = false;
            app.instances.warned = expiry_until(app);
        }
        app.edit_ledger(|l| l.resume(id));
    } else {
        desk.renewing = false;
        desk.outcome = reconnect_failure(outcome).map(ended);
    }
}

fn rechecked(app: &mut LiveApp, account: AccountId, result: &ProbeResult) {
    app.instances.busy = None;
    let health = match result {
        ProbeResult::Instance(_) => InstanceHealth::Reachable,
        _ => InstanceHealth::Unreachable { since: Utc::now() },
    };
    app.instances.seen.health.insert(account, health);
}

pub fn on_event(app: &mut LiveApp, heard: InstancesEvent) {
    match heard {
        InstancesEvent::Loaded(Ok(ledger)) => {
            app.instances.ledger = ledger;
            app.instances.ledger.reconcile(&app.accounts.accounts);
            app.instances.loaded = true;
            super::super::shell_extras::follow_projects(app);
        },
        InstancesEvent::Loaded(Err(cause)) => {
            app.instances.loaded = true;
            app.instances.failed = Some(cause.to_string());
        },
        InstancesEvent::Saved(Err(cause)) => app.instances.failed = Some(cause.to_string()),
        InstancesEvent::Saved(Ok(())) => {},
        InstancesEvent::AddressProbed { address, result } => add::probed(app, &address, result),
        InstancesEvent::Rechecked { account, result } => rechecked(app, account, &result),
        InstancesEvent::SignInEnded {
            account: None,
            outcome,
        } => add::ended(app, outcome),
        InstancesEvent::SignInEnded {
            account: Some(id),
            outcome,
        } => signed_in_again(app, &id, outcome),
        InstancesEvent::Activated(result) => {
            app.instances.busy = None;
            app.instances.failed = result.err().map(|e| e.to_string());
        },
        InstancesEvent::Chosen(result) => choose::chosen(app, &result),
        InstancesEvent::Removed { account, result } => {
            app.instances.busy = None;
            match result {
                Ok(()) => {
                    app.edit_ledger(|l| l.forget(&account));
                },
                Err(cause) => app.instances.failed = Some(cause.to_string()),
            }
        },
        InstancesEvent::People(until) => super::people::observed(app, &until),
        InstancesEvent::Counts(counts) => app.instances.counts = counts,
        InstancesEvent::FloorRead(clients) => super::launch_floor::read(app, &clients),
    }
}
