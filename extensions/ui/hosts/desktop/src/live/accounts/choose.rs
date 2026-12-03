//! The sign-in gate's last two steps when the account reaches several
//! instances: Choose the one this workspace works with, then Finalizing
//! while its first sync lands.

use systemprompt_device::view::{AccountStatus, SyncStatus};
use systemprompt_harness::client::instances::instance_name;
use systemprompt_harness::client::screen::governance::host;
use systemprompt_ui_views::signin::{ChoosableInstance, SignInProblem, SignInStage};
use systemprompt_ui_views::transcript::RowRef;

use super::super::error::LiveError;
use super::super::{Effect, LiveApp};
use super::model::name_text;
use super::{InstancesEffect, account_of, row_id};

// Why: offered only when more than one instance is signed in; one alone is
// the workspace's without asking.
#[must_use]
pub fn choose_stage(app: &LiveApp) -> Option<SignInStage> {
    let mut ledger = app.instances.ledger.clone();
    ledger.reconcile(&app.accounts.accounts);
    let all = &app.accounts.accounts;
    let instances: Vec<ChoosableInstance> = ledger
        .ordered(all)
        .into_iter()
        .filter(|a| a.status == AccountStatus::SignedIn)
        .map(|a| ChoosableInstance {
            id: row_id(&a.id),
            name: name_text(&instance_name(a, &ledger, all)),
            host: host(&a.url),
            skills: 0,
            agents: 0,
            servers: 0,
        })
        .map(|row| with_counts(app, row))
        .collect();
    (instances.len() > 1).then(|| SignInStage::Choose {
        selected: app.accounts.active.as_ref().map(row_id),
        instances,
    })
}

// Why: the sync engine's counts per instance first; the active
// instance's last applied sync when they have not arrived yet.
fn with_counts(app: &LiveApp, mut row: ChoosableInstance) -> ChoosableInstance {
    if let Some(counts) = app
        .instances
        .counts
        .iter()
        .find(|(id, _)| row_id(id) == row.id)
        .map(|(_, counts)| counts)
    {
        row.skills = counts.skills;
        row.agents = counts.agents;
        row.servers = counts.mcp;
    } else if let Some(SyncStatus::Synced {
        account, counts, ..
    }) = &app.sync
        && row_id(account) == row.id
    {
        row.skills = counts.skills;
        row.agents = counts.agents;
        row.servers = counts.mcp;
    }
    row
}

// Why: on the Choose step a row is selected, not probed; `false` leaves
// the press to the address step's own handling.
pub fn choose_instance(app: &mut LiveApp, row: &RowRef) -> bool {
    let Some(gate) = app.gate.as_mut() else {
        return false;
    };
    let SignInStage::Choose { selected, .. } = &mut gate.stage else {
        return false;
    };
    *selected = Some(row.clone());
    true
}

pub fn finish(app: &mut LiveApp) {
    let Some(gate) = app.gate.as_ref() else {
        return;
    };
    let SignInStage::Choose {
        selected: Some(row),
        ..
    } = &gate.stage
    else {
        return;
    };
    let Some(id) = account_of(app, &row.clone()) else {
        return;
    };
    if let Some(gate) = app.gate.as_mut() {
        gate.stage = SignInStage::Finalizing {
            synced: 0,
            total: 0,
        };
    }
    app.push(Effect::Instances(InstancesEffect::Choose(id)));
}

// Why: the store that keeps the accounts refused the choice; only trying
// again helps, which offers the instances again.
pub(super) fn chosen(app: &mut LiveApp, result: &Result<(), LiveError>) {
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    if !matches!(gate.stage, SignInStage::Finalizing { .. }) {
        return;
    }
    match result {
        Ok(()) => app.push(Effect::SyncNow),
        Err(_refused) => gate.stage = SignInStage::Problem(SignInProblem::AccountsUnavailable),
    }
}

// Why: past Success, an account that reaches several instances chooses
// one; with one the gate lets go at once.
pub fn proceed(app: &mut LiveApp) {
    let success = app
        .gate
        .as_ref()
        .is_some_and(|g| matches!(g.stage, SignInStage::Success { .. }));
    if !success {
        return;
    }
    if let Some(stage) = choose_stage(app) {
        if let Some(gate) = app.gate.as_mut() {
            gate.stage = stage;
        }
        return;
    }
    app.gate = None;
    app.signed_in();
    app.follow_key_offer();
}

pub fn retry_choose(app: &mut LiveApp) {
    let stage = choose_stage(app).unwrap_or(SignInStage::Welcome);
    if let Some(gate) = app.gate.as_mut() {
        gate.stage = stage;
    }
}

// Why: the chosen instance's first sync has landed, so the gate lets go and
// the window reads the instance as a first sign-in does.
pub fn finalized(app: &mut LiveApp) {
    let finalizing = app
        .gate
        .as_ref()
        .is_some_and(|g| matches!(g.stage, SignInStage::Finalizing { .. }));
    if finalizing {
        progress(app);
    }
    let synced = matches!(&app.sync, Some(SyncStatus::Synced { account, .. })
        if app.accounts.active.as_ref() == Some(account));
    if finalizing && synced {
        app.gate = None;
        app.signed_in();
        app.follow_key_offer();
    }
}

// Why: Finalizing counts the running sync's items applied out of its
// total, as the chosen instance's sync reports them.
fn progress(app: &mut LiveApp) {
    let Some(SyncStatus::Syncing {
        account,
        applied,
        total,
    }) = &app.sync
    else {
        return;
    };
    if app.accounts.active.as_ref() != Some(account) || *total == 0 {
        return;
    }
    let count = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
    let stage = SignInStage::Finalizing {
        synced: count(*applied),
        total: count(*total),
    };
    if let Some(gate) = app.gate.as_mut() {
        gate.stage = stage;
    }
}
