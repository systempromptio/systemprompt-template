//! The views' models, read from core's ledger, page, status and notices.

use chrono::{DateTime, Utc};
use systemprompt_harness::client::instances::{
    InstanceLedger, InstanceName, InstanceStatus as Core, LapseReason, PageInputs,
    ReconnectFailure, expiry_notice, instance_name, instance_status, instances_page, lapse_notice,
};
use systemprompt_ui_views::accounts::{
    ExpiryNotice, InstanceRow, InstanceStatus, InstancesPage, LapseCause, LapseNotice,
    PillInstance, PillModel, SignInOutcome as Ended,
};
use systemprompt_ui_views::governance::PageLoad;

use super::super::LiveApp;
use super::row_id;

#[must_use]
pub(super) fn name_text(name: &InstanceName) -> String {
    match name {
        InstanceName::Label(text) | InstanceName::Host(text) => text.clone(),
        InstanceName::LabelAndHost { label, host } => format!("{label} ({host})"),
    }
}

const fn cause(reason: LapseReason) -> LapseCause {
    match reason {
        LapseReason::Expired => LapseCause::Expired,
        LapseReason::Revoked => LapseCause::Revoked,
        LapseReason::Refused => LapseCause::Refused,
        LapseReason::SessionEnded => LapseCause::SessionEnded,
    }
}

fn status(core: &Core) -> InstanceStatus {
    match core {
        Core::SignedIn => InstanceStatus::SignedIn,
        Core::SignedOut => InstanceStatus::SignedOut,
        Core::SessionLapsed { reason } => InstanceStatus::Lapsed(cause(*reason)),
        Core::PersonSessionExpired => InstanceStatus::PersonExpired,
        Core::Unreachable { .. } => InstanceStatus::Unreachable,
        Core::VersionTooOld(gap) => InstanceStatus::TooOld {
            version: gap.running.to_string(),
            needs: gap.floor.to_string(),
        },
    }
}

pub(super) const fn ended(failure: ReconnectFailure) -> Ended {
    match failure {
        ReconnectFailure::Denied => Ended::Denied,
        ReconnectFailure::Expired => Ended::TimedOut,
        ReconnectFailure::Unreachable => Ended::Unreachable,
        ReconnectFailure::Failed => Ended::Failed,
    }
}

// Why: the ledger as the views read it: following the accounts as they
// are now, so an instance added since the last change is listed.
fn ledger(app: &LiveApp) -> InstanceLedger {
    let mut ledger = app.instances.ledger.clone();
    ledger.reconcile(&app.accounts.accounts);
    ledger
}

#[must_use]
pub fn page_model(app: &LiveApp) -> InstancesPage {
    let ledger = ledger(app);
    let core = instances_page(PageInputs {
        accounts: &app.accounts,
        ledger: &ledger,
        seen: &app.instances.seen,
        confirming: None,
    });
    let desk = &app.instances;
    InstancesPage {
        load: if desk.loaded {
            PageLoad::Ready
        } else {
            PageLoad::Loading
        },
        rows: core
            .rows
            .iter()
            .map(|row| InstanceRow {
                id: row_id(&row.id),
                label: name_text(&row.name),
                host: row.host.clone(),
                user: row.user.clone(),
                status: status(&row.status),
                active: row.active,
                synced: super::run::synced(app, &row.id),
            })
            .collect(),
        adding: desk.adding.clone(),
        renaming: desk.renaming.clone(),
        rename_problem: desk.rename_problem,
        menu: desk.menu.clone(),
        removing: desk.removing.clone(),
        busy: desk.busy.clone(),
        failed: desk.failed.clone(),
        locale: app.locale,
    }
}

#[must_use]
pub fn pill_model(app: &LiveApp) -> PillModel {
    let ledger = ledger(app);
    let all = &app.accounts.accounts;
    let pill = |a: &systemprompt_device::view::AccountView| PillInstance {
        id: row_id(&a.id),
        label: name_text(&instance_name(a, &ledger, all)),
        status: status(&instance_status(
            a,
            ledger.entry(&a.id),
            &app.instances.seen,
        )),
    };
    let ordered = ledger.ordered(all);
    let current = ordered.iter().find(|a| a.active).map(|a| pill(a));
    let ending_soon = app
        .accounts
        .active
        .as_ref()
        .is_some_and(|id| app.instances.seen.person(id).ends_soon(Utc::now()));
    PillModel {
        current,
        others: ordered
            .iter()
            .filter(|a| !a.active)
            .map(|a| pill(a))
            .collect(),
        open: app.instances.pill_open,
        ending_soon,
        locale: app.locale,
    }
}

// Why: the active instance's lapse first, else the first lapsed one; one
// the person dismissed stays hidden until it lapses again.
#[must_use]
pub fn lapse_model(app: &LiveApp) -> Option<LapseNotice> {
    let ledger = ledger(app);
    let all = &app.accounts.accounts;
    let lapsed = |a: &&systemprompt_device::view::AccountView| {
        ledger.entry(&a.id).is_some_and(|e| e.lapse.is_some())
            && app.instances.dismissed.as_ref() != Some(&a.id)
    };
    let account = all
        .iter()
        .filter(lapsed)
        .find(|a| a.active)
        .or_else(|| all.iter().find(lapsed))?;
    let core = lapse_notice(&app.accounts, &ledger, &account.id)?;
    let can_switch = all.iter().any(|a| {
        a.id != account.id
            && instance_status(a, ledger.entry(&a.id), &app.instances.seen) == Core::SignedIn
    });
    let desk = &app.instances;
    Some(LapseNotice {
        id: row_id(&core.account),
        label: name_text(&core.name),
        cause: cause(core.reason),
        waiting: core.waiting || desk.reconnecting.as_ref() == Some(&core.account),
        outcome: desk.outcome,
        can_switch,
        dismissible: !account.active || core.reason == LapseReason::SessionEnded,
        locale: app.locale,
    })
}

#[must_use]
pub(super) fn expiry_until(app: &LiveApp) -> Option<DateTime<Utc>> {
    expiry_notice(
        &app.accounts,
        &app.instances.seen,
        app.instances.warned,
        Utc::now(),
    )
    .map(|n| n.until)
}

#[must_use]
pub fn expiry_model(app: &LiveApp) -> Option<ExpiryNotice> {
    let core = expiry_notice(
        &app.accounts,
        &app.instances.seen,
        app.instances.warned,
        Utc::now(),
    )?;
    Some(ExpiryNotice {
        id: row_id(&core.account),
        until: super::people::clock(core.until, app.locale),
        renewing: app.instances.renewing,
        outcome: app.instances.outcome.filter(|_| !app.instances.renewing),
        locale: app.locale,
    })
}
