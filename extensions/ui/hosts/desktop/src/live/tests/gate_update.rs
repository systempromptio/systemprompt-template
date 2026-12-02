use std::sync::Arc;

use systemprompt_device::accounts::{AccountsSnapshot, ProbeResult};
use systemprompt_harness::client::screen::destinations::DestinationsModel;
use systemprompt_models::bridge::clients::{DesktopClient, DiscoveryClients};
use systemprompt_models::devices::{AppIdentifier, DevicePlatform};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::signin::{SignInIntent, SignInProblem, SignInStage};
use systemprompt_update::UpdateError;

use super::super::update::floor::RUNNING;
use super::super::{Effect, Event, LiveApp, gate, gate_floor};
use super::{app, probed};

const ADDRESS: &str = "https://acme.example";
const FLOOR: &str = "999.0.0";

// Why: every desktop platform carries the floor, so the case holds on
// whichever platform the tests run.
fn floored() -> DiscoveryClients {
    let client = |platform| {
        DesktopClient::served_by_instance(
            platform,
            AppIdentifier::try_new("io.systemprompt.harness").unwrap_or_else(|e| panic!("{e}")),
            FLOOR.parse().ok(),
        )
    };
    DiscoveryClients {
        windows: client(DevicePlatform::Windows),
        macos: client(DevicePlatform::Macos),
        linux: client(DevicePlatform::Linux),
        ..DiscoveryClients::default()
    }
}

fn probing() -> LiveApp {
    let mut app = app(AccountsSnapshot::default());
    gate::apply(&mut app, SignInIntent::Begin);
    app.address = TextEdit::new("acme.example");
    gate::apply(&mut app, SignInIntent::SubmitAddress);
    app.take_effects();
    app
}

fn stage(app: &LiveApp) -> Option<SignInStage> {
    app.gate.as_ref().map(|g| g.stage.clone())
}

#[test]
fn an_instance_with_no_bridge_discovery_does_not_serve_the_desktop_app() {
    let mut app = probing();
    app.on(Event::Probed {
        address: ADDRESS.to_owned(),
        result: ProbeResult::HarnessHostWithheld,
        offer: DestinationsModel::unstated(),
        clients: DiscoveryClients::default(),
    });
    assert_eq!(
        stage(&app),
        Some(SignInStage::Problem(SignInProblem::NoHarnessHost))
    );
}

#[test]
fn a_build_below_the_floor_is_offered_the_update_and_installs_it() {
    let mut app = probing();
    app.on(Event::Probed {
        address: ADDRESS.to_owned(),
        result: ProbeResult::Instance(probed(ADDRESS)),
        offer: DestinationsModel::unstated(),
        clients: floored(),
    });
    assert_eq!(
        stage(&app),
        Some(SignInStage::BelowMinimum {
            running: RUNNING.to_owned(),
            floor: FLOOR.to_owned(),
            update: true,
        })
    );
    gate::apply(&mut app, SignInIntent::OpenBrowser);
    assert!(
        !app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::SignIn(_))),
        "no sign-in below the floor"
    );
    gate::apply(&mut app, SignInIntent::OpenUpdate);
    assert!(matches!(&app.take_effects()[..], [Effect::FloorUpdate(a)] if a == ADDRESS));
    assert_eq!(stage(&app), Some(SignInStage::Updating { percent: None }));
    app.on(Event::FloorUpdateProgress(42));
    assert_eq!(
        stage(&app),
        Some(SignInStage::Updating { percent: Some(42) })
    );
    app.on(Event::FloorUpdated(Ok(())));
    assert!(matches!(&app.take_effects()[..], [Effect::Quit]));
}

#[test]
fn an_update_that_stops_says_why_and_checking_again_probes_the_address() {
    let mut app = probing();
    app.on(Event::Probed {
        address: ADDRESS.to_owned(),
        result: ProbeResult::Instance(probed(ADDRESS)),
        offer: DestinationsModel::unstated(),
        clients: floored(),
    });
    gate::apply(&mut app, SignInIntent::OpenUpdate);
    app.take_effects();
    app.on(Event::FloorUpdated(Err(Arc::new(UpdateError::Cancelled))));
    assert_eq!(
        stage(&app),
        Some(SignInStage::Problem(SignInProblem::UpdateFailed {
            reason: "The update was cancelled.".to_owned()
        }))
    );
    gate::apply(&mut app, SignInIntent::Retry);
    assert!(matches!(&app.take_effects()[..], [Effect::Probe(a)] if a == ADDRESS));
}

#[test]
fn a_build_within_the_floor_goes_on_to_the_browser() {
    let mut app = probing();
    assert_eq!(gate_floor::below_floor(&floored(), "1000.0.0"), None);
    app.on(Event::Probed {
        address: ADDRESS.to_owned(),
        result: ProbeResult::Instance(probed(ADDRESS)),
        offer: DestinationsModel::unstated(),
        clients: DiscoveryClients::default(),
    });
    assert!(matches!(stage(&app), Some(SignInStage::Browser { .. })));
}
