//! The staged rollout as the window weighs it.
//!
//! An offered release is shown only when core's `rollout::decide` admits
//! this install to it, by its
//! install id's bucket, the instance's organization and floor. A release
//! held back reads as up to date; one the floor forces is required.

use systemprompt_models::bridge::clients::DiscoveryClients;
use systemprompt_update::rollout::{RolloutBucket, RolloutCheck, decide};
use systemprompt_update::{ReleaseManifest, UpdatePhase};

use super::super::LiveApp;
use super::Checked;

impl LiveApp {
    // Why: a release the rollout holds back is not offered; the window
    // keeps saying up to date and remembers the version for the pill.
    pub(super) fn admitted(&mut self, checked: &Checked) -> bool {
        let rollout = &mut self.update.rollout;
        rollout.held = None;
        rollout.required = false;
        let offered = matches!(
            UpdatePhase::checked(&checked.status, &checked.manifest),
            UpdatePhase::Available { .. } | UpdatePhase::Ready { .. }
        );
        if !offered && checked.staged.is_none() {
            return true;
        }
        let admission = weigh(
            &checked.manifest,
            &self.update.policy.version,
            rollout.floor.as_deref(),
            (rollout.organization.as_deref(), rollout.bucket),
        );
        match admission {
            Some((true, required)) => {
                rollout.required = required;
                true
            },
            Some((false, _)) => {
                rollout.held = Some(checked.manifest.version.clone());
                false
            },
            None => true,
        }
    }

    pub(super) fn held_phase(&self) -> UpdatePhase {
        UpdatePhase::UpToDate {
            version: self.update.policy.version.clone(),
        }
    }

    // Why: the rollout weighs the signed-in account's organization (live/
    // gate); none while no account is active.
    pub(in crate::live) fn follow_rollout_org(&mut self) {
        let active = self.accounts.active.as_ref();
        self.update.rollout.organization = self
            .accounts
            .accounts
            .iter()
            .find(|a| Some(&a.id) == active)
            .and_then(|a| a.org.clone());
    }

    // Why: the floor is the minimum version the instance's discovery states
    // for this platform's desktop app (live/update).
    pub(in crate::live) fn note_floor(&mut self, clients: &DiscoveryClients) {
        self.update.rollout.floor = super::floor::platform()
            .and_then(|p| clients.version_floors().floor(p).map(ToString::to_string));
    }

    pub(super) const fn set_install_id(&mut self, id: &uuid::Uuid) {
        self.update.rollout.bucket = Some(RolloutBucket::from_install_id(id));
    }
}

// Why: a release whose versions cannot be read is weighed as no rollout,
// so a bad feed never strands an install; the reason is logged.
fn weigh(
    manifest: &ReleaseManifest,
    running: &str,
    floor: Option<&str>,
    (organization, bucket): (Option<&str>, Option<RolloutBucket>),
) -> Option<(bool, bool)> {
    let check = RolloutCheck {
        offered: &manifest.version,
        running,
        floor,
        rollout: manifest.rollout.as_ref(),
        organization,
        bucket,
    };
    match decide(&check) {
        Ok(admission) => {
            tracing::info!(reason = ?admission.reason, admitted = admission.admitted, "update: the rollout weighed the release");
            Some((admission.admitted, admission.required))
        },
        Err(error) => {
            tracing::warn!(%error, "update: the rollout could not weigh the release");
            None
        },
    }
}
