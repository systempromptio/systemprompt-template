//! The gate over a window whose instance will not work: an instance that
//! never answers its first sync, or refuses the credential, puts the sign-in
//! gate over the window on the problem that names it; the instance answering
//! again lets it go; a gate the person moved on from stays theirs; a rate
//! limit leaves the window as it is.

use chrono::Utc;
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{AccountStatus, SyncCounts, SyncErrorKind, SyncStatus};
use systemprompt_ui_views::signin::{SignInIntent, SignInProblem, SignInStage};

use super::super::{Effect, Event, LiveApp, gate};
use super::{account, app};

fn signed_in() -> (LiveApp, u64) {
    let mut app = app(account(AccountStatus::SignedIn));
    let effects = app.take_effects();
    let round = effects.iter().find_map(|e| match e {
        Effect::SyncWait(round) => Some(*round),
        _ => None,
    });
    let Some(round) = round else {
        panic!("signing in set no bound on the first sync: {effects:?}");
    };
    (app, round)
}

fn synced() -> SyncStatus {
    SyncStatus::Synced {
        account: AccountId::new("acct-1"),
        at: Utc::now(),
        counts: SyncCounts::default(),
    }
}

fn failed(kind: SyncErrorKind) -> SyncStatus {
    SyncStatus::Error {
        account: AccountId::new("acct-1"),
        kind,
        at: Utc::now(),
    }
}

fn problem(app: &LiveApp) -> Option<&SignInProblem> {
    match app.gate.as_ref().map(|g| &g.stage) {
        Some(SignInStage::Problem(problem)) => Some(problem),
        _ => None,
    }
}

#[test]
fn an_instance_that_never_answers_puts_the_gate_over_the_window() {
    let (mut app, round) = signed_in();
    assert!(app.gate.is_none());
    app.on(Event::SyncWaitElapsed(round));
    assert!(matches!(
        problem(&app),
        Some(SignInProblem::Unreachable { .. })
    ));
    assert!(app.gate.as_ref().is_some_and(|g| g.down));
}

#[test]
fn a_refused_credential_puts_the_gate_over_the_window() {
    let (mut app, _) = signed_in();
    app.on(Event::Sync(failed(SyncErrorKind::Refused)));
    assert_eq!(problem(&app), Some(&SignInProblem::Refused));
}

#[test]
fn the_instance_answering_again_lets_the_gate_go() {
    let (mut app, round) = signed_in();
    app.on(Event::SyncWaitElapsed(round));
    assert!(app.gate.is_some());
    app.on(Event::Sync(synced()));
    assert!(app.gate.is_none());
}

#[test]
fn a_gate_the_person_moved_on_from_stays_theirs() {
    let (mut app, round) = signed_in();
    app.on(Event::SyncWaitElapsed(round));
    gate::apply(&mut app, SignInIntent::Retry);
    assert!(matches!(
        app.gate.as_ref().map(|g| &g.stage),
        Some(SignInStage::Instance { .. })
    ));
    app.on(Event::Sync(synced()));
    assert!(app.gate.is_some());
}

#[test]
fn a_rate_limit_leaves_the_window_as_it_is() {
    let (mut app, _) = signed_in();
    app.on(Event::Sync(failed(SyncErrorKind::RateLimited)));
    assert!(app.gate.is_none());
}
