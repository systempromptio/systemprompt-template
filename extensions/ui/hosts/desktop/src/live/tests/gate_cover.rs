//! What covers the window before and around signing in. The desktop reads its
//! accounts in process before the window opens, so its first frame is either
//! the address step or the app: there is no waiting cover and no stall to
//! time out. The gate holds through sign-in and returns on sign-out; the
//! address is checked when the person submits it, an edit during the check
//! drops its answer, and a field error clears once its text is edited.

use systemprompt_device::accounts::{AccountsSnapshot, ProbeResult};
use systemprompt_device::view::SignInOutcome;
use systemprompt_models::bridge::clients::DiscoveryClients;
use systemprompt_ui_screens::destinations::DestinationsModel;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::signin::{AddressProblem, SignInIntent, SignInStage};

use super::super::{Effect, Event, LiveApp, gate};
use super::accounts_instances::two;
use super::{app, probed};

fn answer(app: &mut LiveApp, address: &str, result: ProbeResult) {
    app.on(Event::Probed {
        address: address.to_owned(),
        result,
        offer: DestinationsModel::unstated(),
        clients: DiscoveryClients::default(),
    });
}

fn stage(app: &LiveApp) -> Option<SignInStage> {
    app.gate.as_ref().map(|g| g.stage.clone())
}

const fn idle() -> SignInStage {
    SignInStage::Instance {
        checking: false,
        problem: None,
    }
}

// Why: this tree's sign-in opens on its welcome step, before the address.
const fn first() -> SignInStage {
    SignInStage::Welcome
}

#[test]
fn the_first_frame_is_the_address_step_not_a_waiting_cover() {
    let app = app(AccountsSnapshot::default());
    assert_eq!(stage(&app), Some(first()));
}

#[test]
fn a_launch_already_signed_in_opens_on_the_app() {
    let app = app(two("acme"));
    assert!(app.gate.is_none());
}

#[test]
fn the_gate_holds_through_sign_in_and_returns_on_sign_out() {
    let mut app = app(AccountsSnapshot::default());
    app.address = TextEdit::new("acme.example");
    gate::apply(&mut app, SignInIntent::SubmitAddress);
    answer(
        &mut app,
        "https://acme.example",
        ProbeResult::Instance(probed("https://acme.example")),
    );
    gate::apply(&mut app, SignInIntent::OpenBrowser);
    app.on(Event::SignInEnded(SignInOutcome::SignedIn));
    app.on(Event::Accounts(two("acme")));
    assert!(matches!(stage(&app), Some(SignInStage::Success { .. })));
    let mut app = super::app(two("acme"));
    app.on(Event::Accounts(AccountsSnapshot::default()));
    assert_eq!(stage(&app), Some(first()));
}

#[test]
fn typing_alone_checks_nothing() {
    let mut app = app(AccountsSnapshot::default());
    app.take_effects();
    app.address = TextEdit::new("acme.exa");
    app.address = TextEdit::new("acme.example");
    assert!(app.take_effects().is_empty());
    assert_eq!(stage(&app), Some(first()));
}

#[test]
fn an_edit_during_the_check_drops_its_answer() {
    let mut app = app(AccountsSnapshot::default());
    app.address = TextEdit::new("acme.example");
    gate::apply(&mut app, SignInIntent::SubmitAddress);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Probe(url)] if url == "https://acme.example"
    ));
    app.address = TextEdit::new("beta.example");
    answer(
        &mut app,
        "https://acme.example",
        ProbeResult::Instance(probed("https://acme.example")),
    );
    assert_eq!(stage(&app), Some(idle()));
    assert!(app.gate.as_ref().is_some_and(|g| g.probed.is_none()));
}

#[test]
fn a_field_error_clears_once_its_text_is_edited() {
    let mut app = app(AccountsSnapshot::default());
    app.address = TextEdit::new("acme.example");
    gate::apply(&mut app, SignInIntent::SubmitAddress);
    answer(&mut app, "https://acme.example", ProbeResult::Malformed);
    let gate = app.gate.clone().expect("the gate is up");
    let found = SignInStage::Instance {
        checking: false,
        problem: Some(AddressProblem::NotAnInstance),
    };
    assert_eq!(gate.shown("acme.example"), found);
    assert_eq!(gate.shown("acme.exampl"), idle());
}
