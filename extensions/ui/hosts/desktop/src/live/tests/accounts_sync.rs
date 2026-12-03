//! The sync's progress and counts joined to the sign-in gate, and the
//! rollout floor read on a launch that is already signed in.

use std::collections::HashMap;

use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{SyncCounts, SyncStatus};
use systemprompt_harness::client::instances::InstanceLedger;
use systemprompt_models::bridge::clients::{DesktopClient, DiscoveryClients};
use systemprompt_models::devices::{AppIdentifier, DevicePlatform};
use systemprompt_ui_views::signin::{SignInIntent, SignInStage};
use systemprompt_ui_views::transcript::RowRef;

use super::super::accounts::{self, InstancesEffect, InstancesEvent, choose_stage};
use super::super::update::SavedUpdate;
use super::super::update::floor::platform;
use super::super::{Effect, Event, Gate, gate};
use super::accounts_instances::{signed_in_two, two};
use super::update_machine::{NEWER, app_with, checking, found, policy};

fn counted(skills: u32) -> SyncCounts {
    SyncCounts {
        skills,
        agents: skills + 1,
        mcp: skills + 2,
        ..SyncCounts::default()
    }
}

fn syncing(applied: u32, total: u32) -> Event {
    Event::Sync(SyncStatus::Syncing {
        account: AccountId::new("beta"),
        applied,
        total,
    })
}

fn stage(app: &super::super::LiveApp) -> Option<SignInStage> {
    app.gate.as_ref().map(|g| g.stage.clone())
}

#[test]
fn finalizing_counts_up_as_the_sync_reports() {
    let mut app = signed_in_two();
    app.gate = Some(Gate::at(SignInStage::Choose {
        selected: Some(RowRef("beta".to_owned())),
        instances: Vec::new(),
    }));
    gate::apply(&mut app, SignInIntent::Finish);
    assert_eq!(
        stage(&app),
        Some(SignInStage::Finalizing {
            synced: 0,
            total: 0
        })
    );
    app.on(Event::Accounts(two("beta")));
    app.on(syncing(0, 4));
    assert_eq!(
        stage(&app),
        Some(SignInStage::Finalizing {
            synced: 0,
            total: 4
        })
    );
    app.on(syncing(3, 4));
    assert_eq!(
        stage(&app),
        Some(SignInStage::Finalizing {
            synced: 3,
            total: 4
        })
    );
}

#[test]
fn choose_shows_the_counts_of_every_instance() {
    let mut app = signed_in_two();
    accounts::on_event(
        &mut app,
        InstancesEvent::Counts(HashMap::from([
            (AccountId::new("acme"), counted(4)),
            (AccountId::new("beta"), counted(7)),
        ])),
    );
    let Some(SignInStage::Choose { instances, .. }) = choose_stage(&app) else {
        panic!("two instances are offered");
    };
    let of = |id: &str| {
        instances
            .iter()
            .find(|i| i.id.0 == id)
            .map(|i| (i.skills, i.agents, i.servers))
    };
    assert_eq!(of("acme"), Some((4, 5, 6)));
    assert_eq!(of("beta"), Some((7, 8, 9)));
}

fn floored() -> DiscoveryClients {
    let client = |platform| {
        DesktopClient::served_by_instance(
            platform,
            AppIdentifier::try_new("io.systemprompt.harness").unwrap_or_else(|e| panic!("{e}")),
            NEWER.parse().ok(),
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
fn a_signed_in_launch_reads_the_floor_and_holds_an_update_below_it() {
    let mut app = app_with(SavedUpdate::default(), policy());
    let read = app.take_effects().into_iter().find_map(|e| match e {
        Effect::Instances(InstancesEffect::ReadFloor(url)) => Some(url),
        _ => None,
    });
    assert!(read.is_some(), "the floor is read without a sign-in");
    accounts::on_event(&mut app, InstancesEvent::FloorRead(Box::new(floored())));
    if platform().is_none() {
        return;
    }
    assert_eq!(app.update.rollout.floor.as_deref(), Some(NEWER));
    checking(&mut app);
    app.on(found(None));
    assert!(app.update.rollout.required, "below the floor is required");
    accounts::on_event(
        &mut app,
        InstancesEvent::Loaded(Ok(InstanceLedger::default())),
    );
    app.on(Event::Accounts(app.accounts.clone()));
    assert!(
        !app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Instances(InstancesEffect::ReadFloor(_)))),
        "read once per instance"
    );
}
