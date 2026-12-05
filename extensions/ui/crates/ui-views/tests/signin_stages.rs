// The sign-in view core's machine publishes, reduced to the stage the view
// draws: each step and each fault to its stage.

use systemprompt_models::session::phase::Phase;
use systemprompt_screens::sign_in::{
    SignInFaultKind, SignInPath, SignInStage as FailedAt, SignInStepKind, SignInView,
};
use systemprompt_ui_views::signin::{AddressProblem, SignInProblem, SignInStage, stage_from};

const fn state(step: SignInStepKind, phase: Phase<SignInFaultKind>) -> SignInView {
    SignInView {
        step,
        phase,
        locked_instance: None,
        instance: None,
    }
}

#[test]
fn core_steps_and_faults_reduce_to_stages() {
    let ok = || Phase::Content;
    assert_eq!(
        stage_from(&state(SignInStepKind::EnterAddress, ok()), true),
        SignInStage::Instance {
            checking: false,
            problem: None
        }
    );
    assert_eq!(
        stage_from(
            &state(
                SignInStepKind::Discovering {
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
        stage_from(&state(SignInStepKind::Pairing, ok()), true),
        SignInStage::Browser { waiting: true, .. }
    ));
    assert!(matches!(
        stage_from(&state(SignInStepKind::SignedIn, ok()), true),
        SignInStage::Success { .. }
    ));
    assert_eq!(
        stage_from(&state(SignInStepKind::EnterAddress, ok()), false),
        SignInStage::Problem(SignInProblem::Offline)
    );
    let fault = |f| stage_from(&state(SignInStepKind::Pairing, Phase::Error(f)), true);
    assert_eq!(
        fault(SignInFaultKind::Refused),
        SignInStage::Problem(SignInProblem::Refused)
    );
    assert_eq!(
        fault(SignInFaultKind::CodeExpired),
        SignInStage::Problem(SignInProblem::CodeExpired)
    );
    assert!(matches!(
        fault(SignInFaultKind::Unreachable),
        SignInStage::Problem(SignInProblem::Unreachable { .. })
    ));
    assert_eq!(
        fault(SignInFaultKind::HostWithheld),
        SignInStage::Problem(SignInProblem::NoHarnessHost)
    );
    assert_eq!(
        fault(SignInFaultKind::HostNotEnabledForUser),
        SignInStage::Problem(SignInProblem::NotEnabled)
    );
    assert_eq!(
        fault(SignInFaultKind::NotAnInstance),
        SignInStage::Instance {
            checking: false,
            problem: Some(AddressProblem::NotAnInstance)
        }
    );
}

#[test]
fn a_failed_step_reads_as_its_fault() {
    let failed = state(
        SignInStepKind::Failed {
            at: FailedAt::Exchanging {
                path: Some(SignInPath::PairingCode),
            },
            fault: SignInFaultKind::CodeRejected,
        },
        Phase::Error(SignInFaultKind::CodeRejected),
    );
    assert_eq!(
        stage_from(&failed, true),
        SignInStage::Problem(SignInProblem::Refused)
    );
}
