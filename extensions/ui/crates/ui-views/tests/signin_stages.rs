// Core's sign-in machine reduced to the stage the view draws: each step
// and each fault to its stage.

use systemprompt_harness::client::core::Phase;
use systemprompt_harness::client::sign_in::{SignInFault, SignInState, SignInStep};
use systemprompt_ui_views::signin::{AddressProblem, SignInProblem, SignInStage, stage_from};

fn state(step: SignInStep, phase: Phase<SignInFault>) -> SignInState {
    SignInState {
        step,
        phase,
        locked_instance: None,
        instance: None,
        signed_out: None,
    }
}

#[test]
fn core_steps_and_faults_reduce_to_stages() {
    let ok = || Phase::Content;
    assert_eq!(
        stage_from(&state(SignInStep::EnterAddress, ok()), true),
        SignInStage::Instance {
            checking: false,
            problem: None
        }
    );
    assert_eq!(
        stage_from(
            &state(
                SignInStep::Discovering {
                    address: "a".to_owned()
                },
                ok()
            ),
            true
        ),
        SignInStage::Instance {
            checking: true,
            problem: None
        }
    );
    assert!(matches!(
        stage_from(&state(SignInStep::Pairing, ok()), true),
        SignInStage::Browser { waiting: true, .. }
    ));
    assert!(matches!(
        stage_from(&state(SignInStep::SignedIn, ok()), true),
        SignInStage::Success { .. }
    ));
    assert_eq!(
        stage_from(&state(SignInStep::EnterAddress, ok()), false),
        SignInStage::Problem(SignInProblem::Offline)
    );
    let fault = |f| stage_from(&state(SignInStep::Pairing, Phase::Error(f)), true);
    assert_eq!(
        fault(SignInFault::Refused),
        SignInStage::Problem(SignInProblem::Refused)
    );
    assert_eq!(
        fault(SignInFault::CodeExpired),
        SignInStage::Problem(SignInProblem::CodeExpired)
    );
    assert!(matches!(
        fault(SignInFault::Unreachable),
        SignInStage::Problem(SignInProblem::Unreachable { .. })
    ));
    assert_eq!(
        fault(SignInFault::HarnessHostWithheld),
        SignInStage::Problem(SignInProblem::NoHarnessHost)
    );
    assert_eq!(
        fault(SignInFault::HarnessNotEnabledForUser),
        SignInStage::Problem(SignInProblem::NotEnabled)
    );
    assert_eq!(
        fault(SignInFault::NotAnInstance),
        SignInStage::Instance {
            checking: false,
            problem: Some(AddressProblem::NotAnInstance)
        }
    );
}
