//! The person's own session and the sync's per-instance counts as the
//! window follows them.
//!
//! Core's account store says until when each instance's person session
//! runs (`Accounts::person_sessions`); the window reads it as the accounts
//! change and once a minute, since an end passes with no change to the
//! accounts. An ended session is recorded as a lapse, which the banner names.
//! The sync engine says what it last applied on every instance
//! (`SyncEngine::subscribe_counts`), which the Choose step shows per row.

use std::collections::HashMap;
use std::sync::Once;
use std::time::Duration;

use chrono::{DateTime, Local, Utc};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_harness::client::instances::{LapseReason, LapseRecord, PersonSession};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::settings::ActingAs;

use super::super::LiveApp;
use super::super::runner::ServiceLink;
use super::InstancesEvent;
use super::run::deliver;

// Why: a session's end passes without any change to the accounts, so the
// store is read again at least this often.
const LOOK_AGAIN: Duration = Duration::from_secs(60);

// Why: started with the first ledger read, once for the window's life.
pub(super) fn follow(link: &'static ServiceLink) {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let s = &link.services;
        let mut accounts = s.accounts.subscribe();
        link.runtime.spawn(async move {
            loop {
                deliver(link, InstancesEvent::People(s.accounts.person_sessions()));
                if let Ok(Err(_closed)) = tokio::time::timeout(LOOK_AGAIN, accounts.changed()).await
                {
                    break;
                }
            }
        });
        let mut counts = s.sync.subscribe_counts();
        link.runtime.spawn(async move {
            loop {
                let held = counts.borrow_and_update().clone();
                deliver(link, InstancesEvent::Counts(held));
                if counts.changed().await.is_err() {
                    break;
                }
            }
        });
    });
}

// Why: an instance whose person session has ended keeps its device
// credential but waits for a new device link, which the banner offers.
pub(super) fn observed(app: &mut LiveApp, until: &HashMap<AccountId, DateTime<Utc>>) {
    let now = Utc::now();
    let accounts = app.accounts.accounts.clone();
    app.instances.seen.observe_people(&accounts, until, now);
    for account in &accounts {
        let ended = app.instances.seen.person(&account.id) == PersonSession::Ended;
        let lapsed = app
            .instances
            .ledger
            .entry(&account.id)
            .is_some_and(|e| e.lapse.is_some());
        if !ended || lapsed {
            continue;
        }
        app.instances.dismissed = None;
        let record = LapseRecord {
            reason: LapseReason::SessionEnded,
            at: now,
            kept: true,
            was_active: account.active,
        };
        app.edit_ledger(|l| l.lapse(&account.id, record));
    }
}

// Why: the time of day as the app's language writes it.
#[must_use]
pub fn clock(at: DateTime<Utc>, locale: Locale) -> String {
    let local = at.with_timezone(&Local);
    let pattern = match locale {
        Locale::En => "%-I:%M %p",
        Locale::Es | Locale::Fr | Locale::Nl => "%H:%M",
    };
    local.format(pattern).to_string()
}

// Why: the Settings row shows only while the active instance holds a
// person session; it names who the app acts as and until when.
#[must_use]
pub fn acting(app: &LiveApp) -> Option<ActingAs> {
    let account = app.accounts.active_account()?;
    let person = app.instances.seen.person(&account.id);
    let until = person.until()?;
    Some(ActingAs {
        person: account
            .user
            .clone()
            .unwrap_or_else(|| account.label.clone()),
        until: clock(until, app.locale),
        renewing: app.instances.renewing || matches!(person, PersonSession::Renewing { .. }),
        soon: person.ends_soon(Utc::now()),
    })
}
