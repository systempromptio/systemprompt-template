//! The gate's reading of the library's sign-in, the phone's own pairing
//! steps, the asks its presses make, and home's suggestions.

use systemprompt_mobile::{
    Feature, FeaturePhase, HomeSnapshot, InstanceFacts, SignInFault, SignInPath as LibraryPath,
    SignInPhase, SignInSnapshot, SignInStep, SignOutReason, UpdateOffer, VersionFloors,
};

use super::gate::{Gate, stage};
use super::home::suggestions;
use super::{HostAction, PhoneShell, SignInAsk, camera_refused, scanned};
use crate::signin::{
    AddressProblem, PairingFault, PairingStep, SignInIntent, SignInPath, SignInProblem,
    SignInStage, SignOutNotice, SyncHold,
};

const ADDRESS: &str = "https://acme.example";

fn facts() -> InstanceFacts {
    InstanceFacts {
        address: ADDRESS.to_owned(),
        display_name: Some("Acme".to_owned()),
        sign_in_hint: None,
        attachments: None,
        floors: VersionFloors {
            ios: None,
            android: None,
        },
    }
}

fn snapshot(step: SignInStep, phase: SignInPhase) -> SignInSnapshot {
    SignInSnapshot {
        passkey_offered: false,
        step,
        phase,
        locked_instance: None,
        default_instance: None,
        instance: Some(facts()),
        signed_out: None,
    }
}

fn gate(snapshot: SignInSnapshot) -> Gate {
    Gate {
        sign_in: Some(snapshot),
        ..Gate::default()
    }
}

fn asks(shell: &mut PhoneShell) -> Vec<HostAction> {
    shell.take_actions()
}

#[test]
fn no_sign_in_state_leaves_the_frame_open() {
    assert_eq!(stage(&Gate::default()), None);
}

#[test]
fn each_step_is_a_stage() {
    let content = || SignInPhase::Content;
    assert_eq!(
        stage(&gate(snapshot(SignInStep::EnterAddress, content()))),
        Some(SignInStage::Instance {
            checking: false,
            problem: None
        })
    );
    let mut locked = snapshot(SignInStep::EnterAddress, content());
    locked.locked_instance = Some(ADDRESS.to_owned());
    assert_eq!(
        stage(&gate(locked)),
        Some(SignInStage::Managed {
            address: ADDRESS.to_owned(),
            checking: false
        })
    );
    let mut options = snapshot(
        SignInStep::Options {
            paths: vec![LibraryPath::Browser, LibraryPath::PairingCode],
        },
        content(),
    );
    options.signed_out = Some(SignOutReason::CredentialRefused);
    assert_eq!(
        stage(&gate(options)),
        Some(SignInStage::Options {
            instance: "Acme".to_owned(),
            paths: vec![SignInPath::Browser, SignInPath::Pairing],
            notice: Some(SignOutNotice::CredentialRefused),
        })
    );
    let below = SignInStep::BelowMinimumVersion {
        floor: "2.0.0".to_owned(),
        running: "1.0.0".to_owned(),
        update: Some(UpdateOffer {
            app_id: "io.systemprompt.mobile".to_owned(),
            location: "https://acme.example/app".to_owned(),
        }),
    };
    assert!(matches!(
        stage(&gate(snapshot(below, content()))),
        Some(SignInStage::BelowMinimum { update: true, .. })
    ));
    assert!(matches!(
        stage(&gate(snapshot(
            SignInStep::Exchanging { path: None },
            content()
        ))),
        Some(SignInStage::Restoring { .. })
    ));
    assert!(matches!(
        stage(&gate(snapshot(SignInStep::SignedIn, content()))),
        Some(SignInStage::Sync {
            hold: SyncHold::Syncing,
            ..
        })
    ));
}

#[test]
fn a_fault_names_its_cause_and_a_pairing_fault_stays_on_the_code() {
    let error = |step, fault| stage(&gate(snapshot(step, SignInPhase::Error { fault })));
    assert_eq!(
        error(SignInStep::EnterAddress, SignInFault::UnusableAddress),
        Some(SignInStage::Instance {
            checking: false,
            problem: Some(AddressProblem::Empty)
        })
    );
    assert_eq!(
        error(SignInStep::EnterAddress, SignInFault::Unreachable),
        Some(SignInStage::Problem(SignInProblem::Unreachable {
            address: ADDRESS.to_owned()
        }))
    );
    assert_eq!(
        error(SignInStep::Pairing, SignInFault::CodeRejected),
        Some(SignInStage::Pairing {
            instance: "Acme".to_owned(),
            step: PairingStep::Typing,
            fault: Some(PairingFault::Wrong),
        })
    );
    assert!(matches!(
        error(
            SignInStep::Pairing,
            SignInFault::RateLimited {
                retry_after_secs: Some(30)
            }
        ),
        Some(SignInStage::Pairing {
            fault: Some(PairingFault::RateLimited {
                wait_secs: Some(30)
            }),
            ..
        })
    ));
    assert_eq!(
        error(SignInStep::EnterAddress, SignInFault::CodeExpired),
        Some(SignInStage::Problem(SignInProblem::CodeExpired))
    );
}

#[test]
fn the_camera_steps_are_the_phones_own() {
    let mut shell = PhoneShell::default();
    shell.gate = gate(snapshot(SignInStep::Pairing, SignInPhase::Content));
    super::gate_intents::send(&mut shell, SignInIntent::ScanCode);
    assert_eq!(asks(&mut shell), vec![HostAction::ScanPairingCode]);
    camera_refused(&mut shell);
    assert!(matches!(
        stage(&shell.gate),
        Some(SignInStage::Pairing {
            step: PairingStep::Denied,
            ..
        })
    ));
    scanned(&mut shell, Some(" KQ7-4MZ ".to_owned()));
    assert_eq!(
        asks(&mut shell),
        vec![HostAction::SignIn(SignInAsk::PairingCode(
            "KQ7-4MZ".to_owned()
        ))]
    );
}

#[test]
fn a_press_asks_the_library() {
    let mut shell = PhoneShell::default();
    shell.gate = gate(snapshot(SignInStep::EnterAddress, SignInPhase::Content));
    shell.gate.field = systemprompt_ui_components::theme::rune::TextEdit::new(" acme.example ");
    super::gate_intents::send(&mut shell, SignInIntent::SubmitAddress);
    super::gate_intents::send(&mut shell, SignInIntent::ChoosePairing);
    super::gate_intents::send(&mut shell, SignInIntent::SignOut);
    assert_eq!(
        asks(&mut shell),
        vec![
            HostAction::SignIn(SignInAsk::EnterAddress("acme.example".to_owned())),
            HostAction::SignIn(SignInAsk::ChoosePath(SignInPath::Pairing)),
            HostAction::SignIn(SignInAsk::SignOut),
        ]
    );
}

#[test]
fn home_suggests_only_what_is_admitted_and_only_with_chat() {
    let home = |admitted: Vec<Feature>| HomeSnapshot {
        phase: FeaturePhase::Content,
        admitted,
        disabled: Vec::new(),
        active_runs: None,
        pending_approvals: None,
        agents: None,
        unread: None,
    };
    assert!(suggestions(Some(&home(vec![Feature::Approvals]))).is_empty());
    assert_eq!(
        suggestions(Some(&home(vec![Feature::Chat, Feature::Runs]))),
        vec!["Summarise my active runs".to_owned()]
    );
    assert_eq!(suggestions(None), Vec::<String>::new());
}
