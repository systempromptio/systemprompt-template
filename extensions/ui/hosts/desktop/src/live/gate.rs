//! The sign-in gate: the stage ui-views draws, reduced from the accounts,
//! the probe of the address typed and the browser sign-in's outcome. Every
//! failure lands on the stage that names it (N11).

use systemprompt_device::accounts::{AccountsSnapshot, ProbeResult, ProbedInstance};
use systemprompt_device::view::{SignInFailure, SignInOutcome};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::signin::{
    AddressProblem, KnownInstance, SignInIntent, SignInProblem, SignInStage,
};
use systemprompt_ui_views::transcript::RowRef;

use super::{Effect, LiveApp};

/// Where signing in stands, and the instance the last probe found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    pub stage: SignInStage,
    pub probed: Option<ProbedInstance>,
}

impl Gate {
    #[must_use]
    pub const fn at(stage: SignInStage) -> Self {
        Self {
            stage,
            probed: None,
        }
    }
}

const fn instance_step(checking: bool, problem: Option<AddressProblem>) -> SignInStage {
    SignInStage::Instance { checking, problem }
}

// Why: the address the instance step opens with: the account last used on
// this device, else the brand's default instance.
#[must_use]
pub fn first_address(accounts: &AccountsSnapshot, default_instance: &str) -> String {
    accounts
        .active_account()
        .or_else(|| {
            accounts
                .last_signed_in
                .as_ref()
                .and_then(|id| accounts.account(id))
        })
        .or_else(|| accounts.accounts.first())
        .map_or_else(|| default_instance.to_owned(), |a| a.url.clone())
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

fn submit(app: &mut LiveApp) {
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    match normalise(&app.address.text) {
        None => gate.stage = instance_step(false, Some(AddressProblem::Empty)),
        Some(url) => {
            gate.stage = instance_step(true, None);
            gate.probed = None;
            app.push(Effect::Probe(url));
        },
    }
}

fn browser(gate: &Gate, waiting: bool) -> SignInStage {
    gate.probed
        .as_ref()
        .map_or(instance_step(false, None), |p| SignInStage::Browser {
            instance: p.label.clone(),
            waiting,
            code: None,
        })
}

pub fn apply(app: &mut LiveApp, intent: SignInIntent) {
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    match intent {
        SignInIntent::Begin => gate.stage = instance_step(false, None),
        SignInIntent::SubmitAddress => submit(app),
        SignInIntent::ChooseInstance(RowRef(i)) => {
            let url = i
                .parse::<usize>()
                .ok()
                .and_then(|i| app.accounts.accounts.get(i))
                .map(|a| a.url.clone());
            if let Some(url) = url {
                app.address = TextEdit::new(&url);
                submit(app);
            }
        },
        SignInIntent::OpenBrowser => {
            if let Some(url) = gate.probed.as_ref().map(|p| p.url.clone()) {
                gate.stage = browser(gate, true);
                app.push(Effect::SignIn(url));
            }
        },
        SignInIntent::Back => match gate.stage.clone() {
            SignInStage::Browser { waiting: true, .. } => {
                gate.stage = browser(gate, false);
                app.push(Effect::CancelSignIn);
            },
            SignInStage::Browser { .. } | SignInStage::Problem(_) => {
                gate.stage = instance_step(false, None);
            },
            SignInStage::Instance { .. } => gate.stage = SignInStage::Welcome,
            SignInStage::Welcome | SignInStage::Success { .. } => {},
        },
        SignInIntent::Retry => gate.stage = browser(gate, false),
        SignInIntent::Continue => {
            if matches!(gate.stage, SignInStage::Success { .. }) {
                app.gate = None;
                app.signed_in();
            }
        },
        // Why: the browser sign-in shows no code to copy.
        SignInIntent::CopyCode => {},
    }
}

pub fn probed(app: &mut LiveApp, address: &str, result: ProbeResult) {
    let Some(gate) = app.gate.as_mut() else {
        return;
    };
    if gate.stage != instance_step(true, None) {
        return;
    }
    gate.stage = match result {
        ProbeResult::Instance(found) if found.browser => {
            gate.probed = Some(found);
            browser(gate, false)
        },
        ProbeResult::Instance(_) => SignInStage::Problem(SignInProblem::Incompatible),
        ProbeResult::Unreachable => SignInStage::Problem(SignInProblem::Unreachable {
            address: address.to_owned(),
        }),
        ProbeResult::Malformed | ProbeResult::Unsupported => {
            instance_step(false, Some(AddressProblem::NotAnInstance))
        },
    };
}

fn failure(failure: SignInFailure, address: String) -> SignInProblem {
    match failure {
        SignInFailure::Unreachable => SignInProblem::Unreachable { address },
        SignInFailure::Refused => SignInProblem::Refused,
        SignInFailure::RateLimited => SignInProblem::RateLimited,
        SignInFailure::Incompatible => SignInProblem::Incompatible,
        // Why: ui-views has no stage for an instance refused as insecure;
        // the nearest it names is an instance this build cannot use.
        SignInFailure::Insecure => SignInProblem::Incompatible,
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
    let address = gate.probed.as_ref().map(|p| p.url.clone()).unwrap_or_default();
    gate.stage = match outcome {
        SignInOutcome::SignedIn => SignInStage::Success {
            instance: gate.probed.as_ref().map(|p| p.label.clone()).unwrap_or_default(),
        },
        SignInOutcome::Cancelled => browser(gate, false),
        SignInOutcome::Denied => SignInStage::Problem(SignInProblem::Refused),
        SignInOutcome::Expired => SignInStage::Problem(SignInProblem::CodeExpired),
        SignInOutcome::Failed(f) => SignInStage::Problem(failure(f, address)),
    };
}
