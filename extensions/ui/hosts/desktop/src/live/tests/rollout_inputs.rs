//! What the rollout and the Choose step read from the instance and the
//! account: the floor from the discovery's minimum version, the organization
//! from the signed-in account, and the active instance's synced counts.

use systemprompt_device::accounts::ProbeResult;
use systemprompt_device::view::{SyncCounts, SyncStatus};
use systemprompt_harness::client::screen::destinations::DestinationsModel;
use systemprompt_models::bridge::clients::{DesktopClient, DiscoveryClients};
use systemprompt_models::devices::{AppIdentifier, DevicePlatform};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::signin::{SignInIntent, SignInStage};

use super::super::accounts::choose_stage;
use super::super::update::floor::platform;
use super::super::{Event, gate};
use super::accounts_instances::{signed_in_two, two};
use super::{app, probed};

const FLOOR: &str = "2.4.0";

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

#[test]
fn the_floor_is_the_discovery_minimum_for_this_platform() {
    let mut app = app(systemprompt_device::accounts::AccountsSnapshot::default());
    gate::apply(&mut app, SignInIntent::Begin);
    app.address = TextEdit::new("acme.example");
    gate::apply(&mut app, SignInIntent::SubmitAddress);
    let found = probed("https://acme.example");
    app.on(Event::Probed {
        address: found.url.clone(),
        result: ProbeResult::Instance(found),
        offer: DestinationsModel::unstated(),
        clients: floored(),
    });
    let expected = platform().map(|_| FLOOR.to_owned());
    assert_eq!(app.update.rollout.floor, expected);
}

#[test]
fn the_organization_is_the_signed_in_accounts() {
    let mut snapshot = two("beta");
    snapshot.accounts[1].org = Some("acme-corp".to_owned());
    let mut app = app(snapshot);
    assert_eq!(
        app.update.rollout.organization.as_deref(),
        Some("acme-corp")
    );
    app.on(Event::Accounts(two("acme")));
    assert_eq!(app.update.rollout.organization, None);
}

#[test]
fn the_choose_step_counts_what_the_active_instance_synced() {
    let mut app = signed_in_two();
    app.sync = Some(SyncStatus::Synced {
        account: systemprompt_device::protocol::ids::AccountId::new("acme"),
        at: chrono::Utc::now(),
        counts: SyncCounts {
            skills: 4,
            agents: 2,
            mcp: 3,
            ..SyncCounts::default()
        },
    });
    let Some(SignInStage::Choose { instances, .. }) = choose_stage(&app) else {
        panic!("two instances are offered");
    };
    let acme = instances.iter().find(|i| i.id.0 == "acme");
    assert_eq!(
        acme.map(|i| (i.skills, i.agents, i.servers)),
        Some((4, 2, 3))
    );
    let beta = instances.iter().find(|i| i.id.0 == "beta");
    assert_eq!(beta.map(|i| i.skills), Some(0));
}
