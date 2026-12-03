//! Adding an instance by its address: checked as it is typed, probed once it
//! reads as an address no known instance has, then signed in to in the
//! browser.

use systemprompt_device::accounts::ProbeResult;
use systemprompt_device::view::{SignInFailure, SignInOutcome};
use systemprompt_harness::client::instances::InstanceUrl;
use systemprompt_ui_views::accounts::{AddProbe, UrlProblem, url_problem};
use systemprompt_ui_views::components::theme::rune::TextEdit;

use super::super::{Effect, LiveApp};
use super::InstancesEffect;

pub(super) fn open_add(app: &mut LiveApp) {
    app.instances.edits.url = TextEdit::default();
    app.instances.probing = None;
    app.instances.adding = Some(AddProbe::Idle);
}

pub(super) fn close_add(app: &mut LiveApp) {
    if app.instances.adding == Some(AddProbe::Connecting) {
        app.push(Effect::CancelSignIn);
    }
    app.instances.adding = None;
    app.instances.probing = None;
}

// Why: the view's own check first (a malformed or plain-http address), then
// an address a known instance already has is named as known, before any
// probe goes out.
pub(super) fn url_edited(app: &mut LiveApp) {
    if app.instances.adding.is_none() {
        return;
    }
    let typed = app.instances.edits.url.text.clone();
    let (probe, address) = match (url_problem(&typed), InstanceUrl::parse(&typed)) {
        (Some(problem), _) => (AddProbe::Invalid(problem), None),
        (None, Err(_)) => (AddProbe::Idle, None),
        (None, Ok(url)) if app.accounts.accounts.iter().any(|a| url.names(&a.url)) => {
            (AddProbe::Invalid(UrlProblem::Known), None)
        },
        (None, Ok(url)) => (AddProbe::Probing, Some(url.as_str().to_owned())),
    };
    app.instances.adding = Some(probe);
    app.instances.probing.clone_from(&address);
    if let Some(address) = address {
        app.push(Effect::Instances(InstancesEffect::ProbeAddress(address)));
    }
}

// Why: an answer for an address other than the one in the field is dropped.
pub(super) fn probed(app: &mut LiveApp, address: &str, result: ProbeResult) {
    if app.instances.probing.as_deref() != Some(address) || app.instances.adding.is_none() {
        return;
    }
    let probe = match result {
        ProbeResult::Instance(found) => AddProbe::Reachable { host: found.host },
        ProbeResult::Malformed | ProbeResult::Unreachable => AddProbe::Unreachable,
        ProbeResult::Unsupported | ProbeResult::HarnessHostWithheld => AddProbe::Refused,
    };
    app.instances.adding = Some(probe);
}

pub(super) fn connect(app: &mut LiveApp) {
    let ready = matches!(app.instances.adding, Some(AddProbe::Reachable { .. }));
    if let (true, Some(url)) = (ready, app.instances.probing.clone()) {
        app.instances.adding = Some(AddProbe::Connecting);
        app.push(Effect::Instances(InstancesEffect::SignIn {
            account: None,
            url,
        }));
    }
}

// Why: signed in, the dialog closes and the new instance arrives with the
// accounts; otherwise the dialog stays on what stopped it.
pub(super) fn ended(app: &mut LiveApp, outcome: SignInOutcome) {
    if app.instances.adding != Some(AddProbe::Connecting) {
        return;
    }
    let host = app
        .instances
        .probing
        .as_deref()
        .and_then(|u| InstanceUrl::parse(u).ok())
        .map(|u| u.host())
        .unwrap_or_default();
    app.instances.adding = match outcome {
        SignInOutcome::SignedIn => None,
        SignInOutcome::Denied => Some(AddProbe::Refused),
        SignInOutcome::Failed(SignInFailure::Unreachable) => Some(AddProbe::Unreachable),
        SignInOutcome::Cancelled | SignInOutcome::Expired | SignInOutcome::Failed(_) => {
            Some(AddProbe::Reachable { host })
        },
    };
    if app.instances.adding.is_none() {
        app.instances.probing = None;
    }
}
