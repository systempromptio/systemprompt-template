//! The instances' effects carried out on the tokio side: the account store's
//! probe, browser sign-in, activation and removal, and the ledger's store.

use std::sync::{Arc, PoisonError};

use systemprompt_harness::client::instances::{FileLedgerStore, InstanceBook, InstanceLedger};

use systemprompt_ui_views::components::theme::rune::Tx;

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
