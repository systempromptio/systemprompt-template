//! The first sync that does not land: the bound starts at sign-in, its time
//! passing with nothing applied turns the sync line to an unanswered
//! instance with Retry and the picker to the same words, Retry asks again and
//! waits again, and a sync that lands later takes the words away.

use chrono::Utc;
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{AccountStatus, SyncCounts, SyncStatus};
use systemprompt_harness::client::screen::governance::{Fix, SyncFailure, SyncLine};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::pickers::PickerList;

use super::super::sync_wait::unanswered_words;
use super::super::{Effect, Event, LiveApp, intents};
use super::{account, app};

fn waiting() -> (LiveApp, u64) {
    let mut app = app(account(AccountStatus::SignedIn));
    let effects = app.take_effects();
    let round = effects.iter().find_map(|e| match e {
        Effect::SyncWait(round) => Some(*round),
        _ => None,
    });
    let Some(round) = round else {
        panic!("signing in set no bound on the first sync: {effects:?}");
    };
    app.on(Event::Models(Vec::new()));
    (app, round)
}

fn synced() -> SyncStatus {
    SyncStatus::Synced {
        account: AccountId::new("acct-1"),
        at: Utc::now(),
        counts: SyncCounts::default(),
    }
}

#[test]
fn a_sync_that_never_lands_says_the_instance_has_not_answered() {
    let (mut app, round) = waiting();
    assert!(!matches!(app.sync_line(), SyncLine::Failed { .. }));
    app.on(Event::SyncWaitElapsed(round));
    assert!(app.sync_wait.overdue());
    assert!(matches!(
        app.sync_line(),
        SyncLine::Failed {
            kind: SyncFailure::Unreachable,
            ..
        }
    ));
    let words = unanswered_words("https://acme.example");
    assert!(matches!(app.model_list(), PickerList::Failed { cause } if cause == words));
}

#[test]
fn retry_asks_for_the_sync_and_waits_again() {
    let (mut app, round) = waiting();
    app.on(Event::SyncWaitElapsed(round));
    intents::frame(&mut app, FrameIntent::FixSync(Fix::Wait));
    let effects = app.take_effects();
    assert!(matches!(effects.first(), Some(Effect::SyncNow)));
    assert!(matches!(effects.get(1), Some(Effect::SyncWait(next)) if *next > round));
    assert!(!app.sync_wait.overdue());
    app.on(Event::SyncWaitElapsed(round));
    assert!(!app.sync_wait.overdue());
}

#[test]
fn a_sync_that_lands_later_takes_the_words_away() {
    let (mut app, round) = waiting();
    app.on(Event::SyncWaitElapsed(round));
    app.on(Event::Sync(synced()));
    assert!(!app.sync_wait.overdue());
    assert!(matches!(app.sync_line(), SyncLine::Synced { .. }));
    assert!(matches!(app.model_list(), PickerList::Ready(_)));
}

#[test]
fn a_bound_that_passes_after_the_sync_landed_says_nothing() {
    let (mut app, round) = waiting();
    app.on(Event::Sync(synced()));
    app.on(Event::SyncWaitElapsed(round));
    assert!(!app.sync_wait.overdue());
}
