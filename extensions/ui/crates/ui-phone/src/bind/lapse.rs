//! A sign-in the instance ended, and one it refused, as stages of their own.

use systemprompt_mobile::{
    SignInFault, SignInPath, SignInPhase, SignInSnapshot, SignInStage as FailedAt, SignInStep,
    SignOutReason,
};

use crate::model::{SignInProblem, SignInStage};

// Why: the instance by its name when discovery gave one, else its address.
fn name(snapshot: &SignInSnapshot, address: &str) -> String {
    snapshot
        .instance
        .as_ref()
        .and_then(|facts| facts.display_name.clone())
        .unwrap_or_else(|| address.to_owned())
}

// Why: the instance refused the kept credential, so the session lapsed: the
// card says so and offers that instance again rather than an empty address.
pub(super) fn lapsed(snapshot: &SignInSnapshot) -> Option<SignInStage> {
    if snapshot.signed_out != Some(SignOutReason::CredentialRefused)
        || snapshot.step != SignInStep::EnterAddress
        || matches!(snapshot.phase, SignInPhase::Error { .. })
    {
        return None;
    }
    let address = snapshot
        .instance
        .as_ref()
        .map(|facts| facts.address.clone())
        .or_else(|| snapshot.locked_instance.clone())
        .or_else(|| snapshot.default_instance.clone())?;
    Some(SignInStage::Lapsed {
        instance: name(snapshot, &address),
        address,
    })
}

// Why: a refusal outside the pairing code is the account's, which no field
// on the card fixes; a refused code stays on the code step.
pub(super) fn denied(snapshot: &SignInSnapshot) -> Option<SignInStage> {
    let SignInPhase::Error {
        fault: SignInFault::Refused,
    } = &snapshot.phase
    else {
        return None;
    };
    if matches!(
        snapshot.step,
        SignInStep::Pairing
            | SignInStep::Exchanging {
                path: Some(SignInPath::PairingCode)
            }
            | SignInStep::Failed {
                at: FailedAt::Exchanging {
                    path: Some(SignInPath::PairingCode)
                },
                ..
            }
    ) {
        return None;
    }
    let address = snapshot
        .instance
        .as_ref()
        .map(|facts| facts.address.clone())
        .unwrap_or_default();
    Some(SignInStage::Problem(SignInProblem::Denied {
        instance: name(snapshot, &address),
    }))
}
