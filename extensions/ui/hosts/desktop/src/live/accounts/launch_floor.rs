//! The rollout floor on a launch that is already signed in.
//!
//! A fresh sign-in reads the floor from the instance's probe; a window that
//! opens signed in never probes, so it reads the active instance's apps
//! section once per instance, and the rollout weighs every offered release
//! against it.

use systemprompt_models::bridge::clients::DiscoveryClients;

use super::super::{Effect, LiveApp};
use super::InstancesEffect;

pub(super) fn follow(app: &mut LiveApp) {
    if !app.live || app.gate.is_some() {
        return;
    }
    let Some(account) = app.accounts.active_account() else {
        return;
    };
    if app.instances.floor_read.as_ref() == Some(&account.id) {
        return;
    }
    let url = account.url.clone();
    app.instances.floor_read = Some(account.id.clone());
    app.push(Effect::Instances(InstancesEffect::ReadFloor(url)));
}

pub(super) fn read(app: &mut LiveApp, clients: &DiscoveryClients) {
    app.note_floor(clients);
}
