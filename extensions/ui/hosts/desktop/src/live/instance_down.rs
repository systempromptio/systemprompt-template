//! The sign-in gate over a window whose instance will not work:
//!
//! while the signed-in instance is out of reach (or never answered its first
//! sync), refuses the credential, is insecure, serves no harness host or none
//! for this person, or answers with a bad signature (core's
//! `SyncLine::unusable`), the gate covers the window on the problem that names
//! it, where Retry leads to the address step to sign in again or to another
//! instance.
//!
//! When the instance answers again the gate lets go by itself, unless the
//! person has already moved on from the problem.

use systemprompt_harness::client::screen::governance::SyncFailure;
use systemprompt_ui_views::signin::{SignInProblem, SignInStage};

use super::LiveApp;
use super::gate::Gate;

fn problem(kind: SyncFailure, address: String) -> SignInProblem {
    match kind {
        SyncFailure::Unreachable => SignInProblem::Unreachable { address },
        SyncFailure::Refused => SignInProblem::Refused,
        SyncFailure::Insecure => SignInProblem::Insecure,
        SyncFailure::HarnessHostWithheld => SignInProblem::NoHarnessHost,
        SyncFailure::HarnessNotEnabledForUser => SignInProblem::NotEnabled,
        SyncFailure::RateLimited
        | SyncFailure::KeyChanged
        | SyncFailure::BadSignature
        | SyncFailure::Stale
        | SyncFailure::Invalid
        | SyncFailure::Service => SignInProblem::Unexpected,
    }
}

impl LiveApp {
    #[must_use]
    pub fn instance_down(&self) -> Option<SyncFailure> {
        if !self.live || self.needs_sign_in() {
            return None;
        }
        let line = self.sync_line();
        line.unusable().then(|| line.failure()).flatten()
    }

    // Why: the gate follows the instance after every event and press: it
    // opens over the window when the instance will not work, names a
    // problem that changes while it shows, and lets go when the instance
    // answers. A gate the person opened, or one they moved on from, is theirs.
    pub(super) fn sync_instance_down(&mut self) {
        let down = self.instance_down();
        let address = self
            .accounts
            .active_account()
            .map_or_else(String::new, |a| a.url.clone());
        let on_problem = |gate: &Gate| gate.down && matches!(gate.stage, SignInStage::Problem(_));
        match (self.gate.as_mut(), down) {
            (None, Some(kind)) => {
                let stage = SignInStage::Problem(problem(kind, address));
                self.gate = Some(Gate::down(stage));
            },
            (Some(gate), Some(kind)) if on_problem(gate) => {
                gate.stage = SignInStage::Problem(problem(kind, address));
            },
            (Some(gate), None) if on_problem(gate) => self.gate = None,
            _ => {},
        }
    }
}
