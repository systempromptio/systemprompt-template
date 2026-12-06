//! The gate's steps for a build below the instance's floor.
//!
//! The probe's answer sets the step and reads the floor, Get the update starts
//! the download, its progress is shown, and the app quits once the installer
//! has the update.

use std::sync::Arc;

use systemprompt_device::accounts::ProbeResult;
use systemprompt_models::bridge::clients::DiscoveryClients;
use systemprompt_models::bridge::instance::WindowStatus;
use systemprompt_ui_screens::build::destinations::DestinationsModel;
use systemprompt_ui_views::signin::{AddressProblem, SignInProblem, SignInStage};
use systemprompt_update::UpdateError;

use super::destinations::withheld;
use super::gate::{Gate, browser, instance_step};
use super::update::floor::{APP, RUNNING, platform};
use super::{Effect, LiveApp};

pub(super) fn open_update(app: &mut LiveApp) {
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    let address = match &gate.stage {
        SignInStage::BelowMinimum { update: true, .. } => {
            gate.probed.as_ref().map(|p| p.url.clone())
        },
        _ => None,
    };
    if let Some(address) = address {
        gate.stage = SignInStage::Updating { percent: None };
        app.push(Effect::FloorUpdate(address));
    }
}

// Why: the step a build below the instance's floor stops at, with whether
// the instance serves this platform's app to update to. `None` when the
// instance states no floor for this platform or this build meets it.
#[must_use]
pub fn below_floor(clients: &DiscoveryClients, running: &str) -> Option<SignInStage> {
    let platform = platform()?;
    let floors = clients.version_floors();
    if floors.status(platform, running) != WindowStatus::Below {
        return None;
    }
    Some(SignInStage::BelowMinimum {
        running: running.to_owned(),
        floor: floors.floor(platform)?.to_string(),
        update: clients.desktop(platform).is_some(),
    })
}

pub fn probed(
    app: &mut LiveApp,
    address: &str,
    result: ProbeResult,
    offer: &DestinationsModel,
    clients: &DiscoveryClients,
) {
    app.note_floor(clients);
    let current = super::gate::asked_url(app);
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    if gate.stage != instance_step(true, None) {
        return;
    }
    // Why: an edit made while the check ran makes its answer about an
    // address other than the one in the field, so it is dropped and the field waits
    // for the person to submit what they typed.
    if current.as_deref() != Some(address) {
        gate.stage = instance_step(false, None);
        return;
    }
    let stage = match result {
        ProbeResult::Instance(_) if withheld(offer) => {
            SignInStage::Problem(SignInProblem::NoHarnessHost)
        },
        ProbeResult::Instance(found) => {
            gate.probed = Some(found);
            below_floor(clients, RUNNING).unwrap_or_else(|| browser(gate, false))
        },
        ProbeResult::HostWithheld => SignInStage::Problem(SignInProblem::NoHarnessHost),
        ProbeResult::Unreachable => SignInStage::Problem(SignInProblem::Unreachable {
            address: address.to_owned(),
        }),
        ProbeResult::Malformed | ProbeResult::Unsupported => {
            instance_step(false, Some(AddressProblem::NotAnInstance))
        },
    };
    gate.stage = stage;
}

pub fn update_progress(app: &mut LiveApp, percent: u8) {
    if let Some(gate) = app.gate.as_mut()
        && matches!(gate.stage, SignInStage::Updating { .. })
    {
        gate.stage = SignInStage::Updating {
            percent: Some(percent),
        };
    }
}

// Why: once the installer has the update the app quits, so the installer can
// replace it and start the new build; an update that stopped says so where
// the update was asked for.
pub fn updated(app: &mut LiveApp, result: Result<(), Arc<UpdateError>>) {
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    if !matches!(gate.stage, SignInStage::Updating { .. }) {
        return;
    }
    match result {
        Ok(()) => {
            super::platform_requests::quitting(app);
            app.push(Effect::Quit);
        },
        Err(error) => {
            tracing::warn!(%error, "the update did not install");
            gate.stage = SignInStage::Problem(SignInProblem::UpdateFailed {
                reason: error.user_message(APP),
            });
        },
    }
}

impl Gate {
    // Why: a field error speaks of the text it was found in; once the person
    // edits that text the error does not apply, so the step is drawn
    // without it until the next submit.
    #[must_use]
    pub fn shown(&self, typed: &str) -> SignInStage {
        match &self.stage {
            SignInStage::Instance {
                checking,
                problem: Some(_),
            } if typed != self.asked => instance_step(*checking, None),
            stage => stage.clone(),
        }
    }
}
