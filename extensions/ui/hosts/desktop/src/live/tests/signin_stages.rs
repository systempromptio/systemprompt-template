//! The sign-in gate's Choose and Finalizing steps for an account with two
//! instances, and a sign-in the person declined.

use systemprompt_device::accounts::{AccountsSnapshot, ProbeResult};
use systemprompt_device::view::{SignInOutcome, SyncCounts, SyncStatus};
use systemprompt_harness::client::screen::destinations::DestinationsModel;
use systemprompt_models::bridge::clients::DiscoveryClients;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::signin::{SignInIntent, SignInProblem, SignInStage};
use systemprompt_ui_views::transcript::RowRef;

use super::super::accounts::{InstancesEffect, InstancesEvent, on_event};
use super::super::{Effect, Event, LiveApp, gate};
use super::accounts_instances::two;
use super::{app, probed};

fn to_browser(app: &mut LiveApp) {
    gate::apply(app, SignInIntent::Begin);
    app.address = TextEdit::new("acme.example");
    gate::apply(app, SignInIntent::SubmitAddress);
    let found = probed("https://acme.example");
    app.on(Event::Probed {
        address: found.url.clone(),
        result: ProbeResult::Instance(found),
        offer: DestinationsModel::unstated(),
        clients: DiscoveryClients::default(),
    });
    gate::apply(app, SignInIntent::OpenBrowser);
    app.take_effects();
}

fn stage(app: &LiveApp) -> Option<SignInStage> {
    app.gate.as_ref().map(|g| g.stage.clone())
}

#[test]
fn two_instances_choose_and_finish() {
    let mut app = app(AccountsSnapshot::default());
    to_browser(&mut app);
    app.on(Event::SignInEnded(SignInOutcome::SignedIn));
    app.on(Event::Accounts(two("acme")));
    gate::apply(&mut app, SignInIntent::Continue);
    assert!(matches!(
        stage(&app),
        Some(SignInStage::Choose { ref instances, .. }) if instances.len() == 2
    ));
    gate::apply(
        &mut app,
        SignInIntent::ChooseInstance(RowRef("beta".to_owned())),
    );
    app.take_effects();
    gate::apply(&mut app, SignInIntent::Finish);
    assert_eq!(
        stage(&app),
        Some(SignInStage::Finalizing {
            synced: 0,
            total: 0
        })
    );
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Instances(InstancesEffect::Choose(id))] if id.as_str() == "beta"
    ));
    on_event(&mut app, InstancesEvent::Chosen(Ok(())));
    app.on(Event::Accounts(two("beta")));
    app.on(Event::Sync(SyncStatus::Synced {
        account: systemprompt_device::protocol::ids::AccountId::new("beta"),
        at: chrono::Utc::now(),
        counts: SyncCounts::default(),
    }));
    assert!(app.gate.is_none());
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::ListSessions(_)))
    );
}

#[test]
fn a_store_that_refuses_the_choice_is_named() {
    let mut app = app(AccountsSnapshot::default());
    to_browser(&mut app);
    app.on(Event::SignInEnded(SignInOutcome::SignedIn));
    app.on(Event::Accounts(two("acme")));
    gate::apply(&mut app, SignInIntent::Continue);
    gate::apply(&mut app, SignInIntent::Finish);
    on_event(
        &mut app,
        InstancesEvent::Chosen(Err(super::failed("the store is locked"))),
    );
    assert_eq!(
        stage(&app),
        Some(SignInStage::Problem(SignInProblem::AccountsUnavailable))
    );
    gate::apply(&mut app, SignInIntent::Retry);
    assert!(matches!(stage(&app), Some(SignInStage::Choose { .. })));
}

#[test]
fn a_declined_sign_in_is_named_and_cancel_stops_the_wait() {
    let mut app = app(AccountsSnapshot::default());
    to_browser(&mut app);
    gate::apply(&mut app, SignInIntent::Cancel);
    assert!(matches!(&app.take_effects()[..], [Effect::CancelSignIn]));
    gate::apply(&mut app, SignInIntent::OpenBrowser);
    app.on(Event::SignInEnded(SignInOutcome::Denied));
    assert_eq!(
        stage(&app),
        Some(SignInStage::Problem(SignInProblem::Denied))
    );
}
