//! The sign-in gate: the stage ui-views draws, reduced from the accounts, the
//! probe of the address typed and the browser sign-in's outcome.
//!
//! Every failure lands on the stage that names it (N11), and an instance that
//! serves no harness is named at its address, before any credential.

use systemprompt_device::accounts::{AccountsSnapshot, ProbedInstance};
use systemprompt_device::view::{SignInFailure, SignInOutcome};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::signin::{
    AddressProblem, KnownInstance, SignInIntent, SignInProblem, SignInStage,
};
use systemprompt_ui_views::transcript::RowRef;

use super::gate_floor::open_update;
use super::{Effect, LiveApp};

/// Where signing in stands, the instance the last probe found,
///
/// and whether the gate is over the window because the signed-in instance will
/// not work (`down`, set by `instance_down`), so it lets go when that instance
/// answers again.
#[derive(Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate the desktop sign-in gate over the window, not an engine tool gate
pub struct Gate {
    pub stage: SignInStage,
    pub probed: Option<ProbedInstance>,
    pub down: bool,
    pub asked: String,
}

impl Gate {
    #[must_use]
    pub const fn at(stage: SignInStage) -> Self {
        Self {
            stage,
            probed: None,
            down: false,
            asked: String::new(),
        }
    }

    #[must_use]
    pub const fn down(stage: SignInStage) -> Self {
        Self {
            stage,
            probed: None,
            down: true,
            asked: String::new(),
        }
    }
}

pub(super) const fn instance_step(checking: bool, problem: Option<AddressProblem>) -> SignInStage {
    SignInStage::Instance { checking, problem }
}

// Why: the address the instance step opens with: the account last used on
// this device, else empty, where the field shows the brand's default
// instance as its suggestion or, with none, what to enter.
#[must_use]
pub fn first_address(accounts: &AccountsSnapshot) -> String {
    accounts
        .active_account()
        .or_else(|| {
            accounts
                .last_signed_in
                .as_ref()
                .and_then(|id| accounts.account(id))
        })
        .or_else(|| accounts.accounts.first())
        .map_or_else(String::new, |a| a.url.clone())
}

#[must_use]
pub fn known(accounts: &AccountsSnapshot) -> Vec<KnownInstance> {
    accounts
        .accounts
        .iter()
        .enumerate()
        .map(|(i, a)| KnownInstance {
            id: RowRef(i.to_string()),
            name: a.label.clone(),
            host: a.url.clone(),
        })
        .collect()
}

// Why: a bare host is an https instance; an address with a scheme is taken
// as typed, so a local instance on http still works.
#[must_use]
pub fn normalise(address: &str) -> Option<String> {
    let address = address.trim().trim_end_matches('/');
    if address.is_empty() {
        return None;
    }
    if address.contains("://") {
        return Some(address.to_owned());
    }
    Some(format!("https://{address}"))
}

// Why: an empty field takes the brand's default instance, which it offers
// as its suggestion; with no default it says the address is missing.
pub(super) fn asked_url(app: &LiveApp) -> Option<String> {
    normalise(&app.address.text).or_else(|| app.default_instance.as_deref().and_then(normalise))
}

fn submit(app: &mut LiveApp) {
    let typed = asked_url(app);
    let asked = app.address.text.clone();
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    gate.asked = asked;
    match typed {
        None => gate.stage = instance_step(false, Some(AddressProblem::Empty)),
        Some(url) => {
            gate.stage = instance_step(true, None);
            gate.probed = None;
            app.push(Effect::Probe(url));
        },
    }
}

pub(super) fn browser(gate: &Gate, waiting: bool) -> SignInStage {
    gate.probed
        .as_ref()
        .map_or(instance_step(false, None), |p| SignInStage::Browser {
            instance: p.label.clone(),
            waiting,
            code: None,
        })
}

fn back(app: &mut LiveApp) {
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    match gate.stage.clone() {
        SignInStage::Browser { waiting: true, .. } => {
            let stage = browser(gate, false);
            gate.stage = stage;
            app.push(Effect::CancelSignIn);
        },
        SignInStage::Browser { .. }
        | SignInStage::Problem(_)
        | SignInStage::BelowMinimum { .. } => {
            gate.stage = instance_step(false, None);
        },
        SignInStage::Instance { .. } | SignInStage::Choose { .. } => {
            gate.stage = SignInStage::Welcome;
        },
        // Why: a key review is answered by trusting the key or signing
        // out, never stepped back from (`key_trust`); an update in flight
        // may already be with the installer, so the window waits for it; the
        // rest are the phone's steps, which the desktop's gate never holds.
        SignInStage::Welcome
        | SignInStage::Success { .. }
        | SignInStage::KeyTrust { .. }
        | SignInStage::Sync { .. }
        | SignInStage::Updating { .. }
        | SignInStage::Restoring { .. }
        | SignInStage::Managed { .. }
        | SignInStage::Options { .. }
        | SignInStage::Pairing { .. }
        | SignInStage::Finalizing { .. } => {},
    }
}

pub fn apply(app: &mut LiveApp, intent: SignInIntent) {
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    match intent {
        SignInIntent::Begin => gate.stage = instance_step(false, None),
        SignInIntent::SubmitAddress => submit(app),
        SignInIntent::ChooseInstance(row) => {
            if super::accounts::choose_instance(app, &row) {
                return;
            }
            let url = row
                .0
                .parse::<usize>()
                .ok()
                .and_then(|i| app.accounts.accounts.get(i))
                .map(|a| a.url.clone());
            if let Some(url) = url {
                app.address = TextEdit::new(&url);
                submit(app);
            }
        },
        // Why: below the floor the instance would refuse the sign-in, so the
        // browser opens only once the build meets it.
        SignInIntent::OpenBrowser
            if matches!(
                gate.stage,
                SignInStage::BelowMinimum { .. } | SignInStage::Updating { .. }
            ) => {},
        SignInIntent::OpenBrowser => {
            if let Some(url) = gate.probed.as_ref().map(|p| p.url.clone()) {
                let stage = browser(gate, true);
                gate.stage = stage;
                app.push(Effect::SignIn(url));
            }
        },
        SignInIntent::Back | SignInIntent::Cancel => back(app),
        SignInIntent::Retry
            if gate.stage == SignInStage::Problem(SignInProblem::AccountsUnavailable) =>
        {
            super::accounts::retry_choose(app);
        },
        // Why: a key that could not be kept is asked for again from its
        // review; a refusal at the address (no harness served) goes back to
        // the address; any other retries the browser step.
        SignInIntent::Retry if matches!(gate.stage, SignInStage::Sync { .. }) => app.review_key(),
        // Why: a floor is cured on the instance, so checking again probes the
        // address again rather than open a browser it would refuse.
        SignInIntent::Retry
            if matches!(
                gate.stage,
                SignInStage::BelowMinimum { .. }
                    | SignInStage::Problem(SignInProblem::UpdateFailed { .. })
            ) =>
        {
            submit(app);
        },
        SignInIntent::Retry => {
            let stage = if gate.probed.is_some() {
                browser(gate, false)
            } else {
                instance_step(false, None)
            };
            gate.stage = stage;
        },
        SignInIntent::Continue => super::accounts::proceed(app),
        SignInIntent::Finish => super::accounts::finish(app),
        SignInIntent::SignOut => app.sign_out(),
        SignInIntent::TrustKey => app.trust_key(),
        SignInIntent::OpenUpdate => open_update(app),
        // Why: the browser sign-in shows no code to copy, and the rest are
        // the phone's intents, whose steps the desktop never draws.
        SignInIntent::CopyCode
        | SignInIntent::ChooseBrowser
        | SignInIntent::ChoosePasskey
        | SignInIntent::ChoosePairing
        | SignInIntent::ScanCode
        | SignInIntent::TypeCode
        | SignInIntent::SubmitCode => {},
    }
}

fn failure(failure: SignInFailure, address: String) -> SignInProblem {
    match failure {
        SignInFailure::Unreachable => SignInProblem::Unreachable { address },
        SignInFailure::Refused => SignInProblem::Refused,
        SignInFailure::RateLimited => SignInProblem::RateLimited,
        SignInFailure::Incompatible => SignInProblem::Incompatible,
        SignInFailure::Insecure => SignInProblem::Insecure,
        SignInFailure::HostWithheld => SignInProblem::NoHarnessHost,
        SignInFailure::HostNotEnabledForUser => SignInProblem::NotEnabled,
        SignInFailure::Failed => SignInProblem::Unexpected,
    }
}

pub fn ended(app: &mut LiveApp, outcome: SignInOutcome) {
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    if !matches!(gate.stage, SignInStage::Browser { waiting: true, .. }) {
        return;
    }
    let address = gate
        .probed
        .as_ref()
        .map(|p| p.url.clone())
        .unwrap_or_default();
    let stage = match outcome {
        SignInOutcome::SignedIn => SignInStage::Success {
            instance: gate
                .probed
                .as_ref()
                .map(|p| p.label.clone())
                .unwrap_or_default(),
        },
        SignInOutcome::Cancelled => browser(gate, false),
        SignInOutcome::Denied => SignInStage::Problem(SignInProblem::Denied),
        SignInOutcome::Expired => SignInStage::Problem(SignInProblem::CodeExpired),
        SignInOutcome::Failed(f) => SignInStage::Problem(failure(f, address)),
    };
    gate.stage = stage;
}
