//! The instances' effects carried out on the tokio side: the account store's
//! probe, browser sign-in, activation and removal, and the ledger's store.

use std::sync::{Arc, Once, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use chrono::{Local, Utc};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::SyncStatus;

use systemprompt_harness::client::instances::{FileLedgerStore, InstanceBook, InstanceLedger};

use systemprompt_ui_views::accounts::Synced;
use systemprompt_ui_views::components::theme::rune::Tx;

use super::super::Effect;
use super::super::LiveApp;
use super::super::error::LiveError;
use super::super::runner::{ServiceLink, settle};
use super::super::services::Services;
use super::effect::{InstancesEffect, InstancesEvent};

// Why: the ledger's file sits beside the window's state, opened on the
// first read; one that could not be opened is named and tried again on the
// next call, so Retry can succeed.
fn book(s: &Services) -> Result<InstanceBook, LiveError> {
    let mut held = s.held.book.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(book) = held.as_ref() {
        return Ok(book.clone());
    }
    let store = FileLedgerStore::new(s.paths.state.join("instances.json"));
    let book = InstanceBook::open(Arc::new(store))
        .map_err(|e| LiveError::from(std::io::Error::other(e)))?;
    *held = Some(book.clone());
    drop(held);
    Ok(book)
}

fn save(s: &Services, ledger: InstanceLedger) -> Result<(), LiveError> {
    book(s)?
        .edit(move |held| *held = ledger)
        .map_err(|e| LiveError::from(std::io::Error::other(e)))
}

async fn answer(s: &'static Services, effect: InstancesEffect) -> InstancesEvent {
    match effect {
        InstancesEffect::Load => InstancesEvent::Loaded(book(s).map(|book| book.ledger())),
        InstancesEffect::Save(ledger) => InstancesEvent::Saved(save(s, ledger)),
        InstancesEffect::ProbeAddress(address) => {
            let result = s.accounts.probe(&address).await;
            InstancesEvent::AddressProbed { address, result }
        },
        InstancesEffect::Recheck { account, url } => InstancesEvent::Rechecked {
            account,
            result: s.accounts.probe(&url).await,
        },
        InstancesEffect::SignIn { account, url } => InstancesEvent::SignInEnded {
            account,
            outcome: s.accounts.sign_in_browser(&url, true).outcome().await,
        },
        InstancesEffect::Activate(id) => {
            InstancesEvent::Activated(s.accounts.activate(&id).map_err(LiveError::from))
        },
        InstancesEffect::Choose(id) => {
            InstancesEvent::Chosen(s.accounts.activate(&id).map_err(LiveError::from))
        },
        InstancesEffect::Remove(account) => {
            let result = s.accounts.remove(&account).map_err(LiveError::from);
            InstancesEvent::Removed { account, result }
        },
        InstancesEffect::ReadFloor(url) => {
            InstancesEvent::FloorRead(Box::new(super::super::update::floor::clients(&url).await))
        },
        // Why: opened on the window's side before any task is spawned.
        InstancesEffect::OpenInstance(_) => InstancesEvent::Saved(Ok(())),
    }
}

pub fn run(link: &'static ServiceLink, effect: InstancesEffect) {
    if let InstancesEffect::OpenInstance(url) = &effect {
        if let Err(error) = open::that_detached(url) {
            tracing::warn!(%error, "the instance's page did not open");
        }
        return;
    }
    if matches!(effect, InstancesEffect::Load) {
        super::people::follow(link);
        watch_resume(link);
    }
    let s = &link.services;
    link.runtime
        .spawn(async move { deliver(link, answer(s, effect).await) });
}

// Why: the answer is applied on the window's thread, as an `Event` is.
pub(super) fn deliver(link: &'static ServiceLink, heard: InstancesEvent) {
    link.handle.update(move |app: &mut LiveApp, _: &mut Tx| {
        super::on_event(app, heard);
        settle(app);
    });
}

// Why: when the instance last synced, from the sync's last answer for it;
// past a day it reads as the date and clock time in the person's locale.
pub(super) fn synced(app: &LiveApp, id: &AccountId) -> Option<Synced> {
    let Some(SyncStatus::Synced { account, at, .. }) = app.sync.as_ref() else {
        return None;
    };
    (account == id).then(|| {
        let at = *at;
        Synced::since((Utc::now() - at).num_seconds(), || {
            let day = at.with_timezone(&Local).format("%x").to_string();
            format!("{day} {}", super::people::clock(at, app.locale))
        })
    })
}

const LOOK: Duration = Duration::from_secs(15);
const SLEPT: Duration = Duration::from_secs(30);

// Why: the monotonic clock stands still while the computer sleeps and the
// wall clock does not, so a wall gap well past the monotonic one between two
// looks is a resume from sleep (Electron's powerMonitor "resume").
pub fn woke(wall: Duration, monotonic: Duration) -> bool {
    wall.saturating_sub(monotonic) >= SLEPT
}

fn watch_resume(link: &'static ServiceLink) {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        link.runtime.spawn(async move {
            let (mut wall, mut mono) = (SystemTime::now(), Instant::now());
            loop {
                tokio::time::sleep(LOOK).await;
                let (now_wall, now_mono) = (SystemTime::now(), Instant::now());
                let gap = now_wall.duration_since(wall).unwrap_or_default();
                if woke(gap, now_mono - mono) {
                    link.handle.update(|app: &mut LiveApp, _: &mut Tx| {
                        resumed(app);
                        settle(app);
                    });
                }
                (wall, mono) = (now_wall, now_mono);
            }
        });
    });
}

// Why: on resume every instance is checked again and the active one syncs
// now, instead of waiting for the next poll.
pub fn resumed(app: &mut LiveApp) {
    let checks: Vec<_> = app
        .accounts
        .accounts
        .iter()
        .map(|a| (a.id.clone(), a.url.clone()))
        .collect();
    for (account, url) in checks {
        app.push(Effect::Instances(InstancesEffect::Recheck { account, url }));
    }
    if app.accounts.active_account().is_some() {
        app.push(Effect::SyncNow);
    }
}
