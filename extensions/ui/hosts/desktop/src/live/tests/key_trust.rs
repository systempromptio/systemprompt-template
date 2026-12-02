//! The manifest key's review: a first key is asked about and Trust pins
//! exactly the one shown, Cancel signs out, a changed key shows both
//! fingerprints and is not applied until trusted, the title bar's control
//! opens the review, a key that could not be kept is retried from the
//! review, and a pending review is never read as an unanswered instance.

use chrono::Utc;
use systemprompt_device::accounts::{AccountsSnapshot, PendingKeyOffer};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{
    AccountStatus, KeyFingerprint, KeyOffer, SyncErrorKind, SyncStatus,
};
use systemprompt_harness::client::screen::governance::Fix;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::signin::{SignInIntent, SignInStage, SyncHold};

use super::super::{Effect, Event, gate, intents};
use super::{account, app, failed, signed_in};

const OLD: &str = "sha256:00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const NEW: &str = "sha256:ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100";
const ADDRESS: &str = "https://acme.example";

fn offered(pinned: Option<&str>) -> AccountsSnapshot {
    let mut snapshot = account(AccountStatus::SignedIn);
    snapshot.offers = vec![PendingKeyOffer {
        account: AccountId::new("acct-1"),
        offer: KeyOffer {
            pinned: pinned.map(KeyFingerprint::new),
            offered: KeyFingerprint::new(NEW),
        },
    }];
    snapshot
}

fn review(pinned: Option<&str>) -> SignInStage {
    SignInStage::KeyTrust {
        instance: ADDRESS.to_owned(),
        offered: NEW.to_owned(),
        pinned: pinned.map(ToOwned::to_owned),
    }
}

fn key_changed() -> SyncStatus {
    SyncStatus::Error {
        account: AccountId::new("acct-1"),
        kind: SyncErrorKind::KeyChanged,
        at: Utc::now(),
    }
}

#[test]
fn a_first_key_is_asked_about_and_trust_pins_the_one_shown() {
    let mut app = signed_in();
    app.on(Event::Accounts(offered(None)));
    assert_eq!(
        app.gate.as_ref().map(|g| g.stage.clone()),
        Some(review(None))
    );
    assert!(
        !app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Trust { .. }))
    );
    gate::apply(&mut app, SignInIntent::TrustKey);
    let effects = app.take_effects();
    assert!(
        matches!(&effects[..], [Effect::Trust { key, .. }] if key.as_str() == NEW),
        "{effects:?}"
    );
    gate::apply(&mut app, SignInIntent::TrustKey);
    assert!(app.take_effects().is_empty(), "one trust at a time");
    app.on(Event::Trusted(Ok(())));
    assert!(matches!(app.take_effects().first(), Some(Effect::SyncNow)));
    app.on(Event::Accounts(account(AccountStatus::SignedIn)));
    assert!(app.gate.is_none());
    assert!(!app.key_awaits_review());
}

#[test]
fn cancel_on_a_first_key_signs_out() {
    let mut app = signed_in();
    app.on(Event::Accounts(offered(None)));
    app.take_effects();
    gate::apply(&mut app, SignInIntent::SignOut);
    let effects = app.take_effects();
    assert!(
        matches!(&effects[..], [Effect::SignOut(id)] if id == &AccountId::new("acct-1")),
        "{effects:?}"
    );
    app.on(Event::Accounts(account(AccountStatus::SignedOut)));
    assert!(matches!(
        app.gate.as_ref().map(|g| &g.stage),
        Some(SignInStage::Instance { .. })
    ));
}

#[test]
fn a_changed_key_shows_both_and_is_not_applied_until_trusted() {
    let mut app = signed_in();
    app.on(Event::Sync(key_changed()));
    app.on(Event::Accounts(offered(Some(OLD))));
    assert!(
        app.gate.is_none(),
        "a changed key waits for the title bar's control"
    );
    assert!(app.key_awaits_review());
    assert!(!app.sync_applied());
    assert!(
        !app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Trust { .. }))
    );
    intents::frame(&mut app, FrameIntent::FixSync(Fix::ReviewKey));
    assert_eq!(
        app.gate.as_ref().map(|g| g.stage.clone()),
        Some(review(Some(OLD)))
    );
    gate::apply(&mut app, SignInIntent::Back);
    assert_eq!(
        app.gate.as_ref().map(|g| g.stage.clone()),
        Some(review(Some(OLD)))
    );
    assert!(app.take_effects().is_empty(), "nothing is trusted silently");
    gate::apply(&mut app, SignInIntent::TrustKey);
    assert!(matches!(&app.take_effects()[..], [Effect::Trust { key, .. }] if key.as_str() == NEW));
}

#[test]
fn the_title_bar_control_opens_the_review_only_while_a_key_awaits_it() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::FixSync(Fix::ReviewKey));
    assert!(app.gate.is_none());
    app.on(Event::Accounts(offered(Some(OLD))));
    intents::frame(&mut app, FrameIntent::FixSync(Fix::ReviewKey));
    assert!(matches!(
        app.gate.as_ref().map(|g| &g.stage),
        Some(SignInStage::KeyTrust {
            pinned: Some(_),
            ..
        })
    ));
}

#[test]
fn a_key_that_could_not_be_kept_is_retried_from_its_review() {
    let mut app = signed_in();
    app.on(Event::Accounts(offered(None)));
    gate::apply(&mut app, SignInIntent::TrustKey);
    app.take_effects();
    app.on(Event::Trusted(Err(failed("the secure store is locked"))));
    let held = SignInStage::Sync {
        instance: ADDRESS.to_owned(),
        hold: SyncHold::PinUnwritable,
    };
    assert_eq!(app.gate.as_ref().map(|g| g.stage.clone()), Some(held));
    gate::apply(&mut app, SignInIntent::Retry);
    assert_eq!(
        app.gate.as_ref().map(|g| g.stage.clone()),
        Some(review(None))
    );
}

#[test]
fn a_pending_review_is_not_an_unanswered_instance() {
    let mut app = app(offered(None));
    let effects = app.take_effects();
    let Some(round) = effects.iter().find_map(|e| match e {
        Effect::SyncWait(round) => Some(*round),
        _ => None,
    }) else {
        panic!("signing in set no bound on the first sync: {effects:?}");
    };
    app.on(Event::SyncWaitElapsed(round));
    assert!(!app.sync_wait.overdue());
    assert!(app.unanswered_cause().is_none());
    assert!(matches!(
        app.gate.as_ref().map(|g| &g.stage),
        Some(SignInStage::KeyTrust { pinned: None, .. })
    ));
}
