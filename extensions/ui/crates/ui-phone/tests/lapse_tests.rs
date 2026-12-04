// A lapsed sign-in and a refused one: the client's snapshot becomes a stage
// of its own, each drawn with one heading, and the way back reaches the client.

use systemprompt_mobile::{
    InstanceFacts, SignInFault, SignInPath, SignInPhase, SignInSnapshot, SignInStep, SignOutReason,
    VersionFloors,
};
use systemprompt_ui_phone::Intent;
use systemprompt_ui_phone::bind::sign_in_stage;
use systemprompt_ui_phone::components::locale::Locale;
use systemprompt_ui_phone::model::{SignInProblem, SignInStage};

use crate::support::{COMPACT, REGULAR, assert_labelled, find, phone, run, tap};

fn snapshot(step: SignInStep, phase: SignInPhase) -> SignInSnapshot {
    SignInSnapshot {
        default_instance: None,
        passkey_offered: false,
        step,
        phase,
        locked_instance: None,
        instance: Some(InstanceFacts {
            address: "https://acme.example".to_owned(),
            display_name: Some("Acme".to_owned()),
            sign_in_hint: None,
            attachments: None,
            floors: VersionFloors {
                ios: None,
                android: None,
            },
        }),
        signed_out: None,
    }
}

fn lapsed() -> SignInStage {
    SignInStage::Lapsed {
        instance: "Acme".to_owned(),
        address: "https://acme.example".to_owned(),
    }
}

#[test]
fn a_refused_credential_is_a_lapse_on_that_instance() {
    let mut ended = snapshot(SignInStep::EnterAddress, SignInPhase::Empty);
    ended.signed_out = Some(SignOutReason::CredentialRefused);
    assert_eq!(sign_in_stage(Locale::En, &ended), lapsed());
    ended.signed_out = Some(SignOutReason::UserSignedOut);
    assert!(matches!(
        sign_in_stage(Locale::En, &ended),
        SignInStage::Address { .. }
    ));
}

#[test]
fn a_refusal_outside_the_code_is_denied_and_a_refused_code_stays_on_its_step() {
    let refused = SignInPhase::Error {
        fault: SignInFault::Refused,
    };
    assert_eq!(
        sign_in_stage(
            Locale::En,
            &snapshot(
                SignInStep::Exchanging {
                    path: Some(SignInPath::Browser)
                },
                refused.clone()
            )
        ),
        SignInStage::Problem(SignInProblem::Denied {
            instance: "Acme".to_owned()
        })
    );
    assert!(matches!(
        sign_in_stage(Locale::En, &snapshot(SignInStep::Pairing, refused)),
        SignInStage::Pairing { .. }
    ));
}

#[test]
fn both_steps_draw_one_heading_at_both_sizes() {
    let denied = SignInStage::Problem(SignInProblem::Denied {
        instance: "Acme".to_owned(),
    });
    for size in [COMPACT, REGULAR] {
        for stage in [lapsed(), denied.clone()] {
            let (mut state, _) = phone(size);
            state.signin = stage;
            let rt = run(state, size, false);
            assert_eq!(find(&rt, "signin-heading").role, "heading");
            assert_labelled(&rt);
        }
    }
}

#[test]
fn signing_in_again_asks_the_same_instance() {
    let (mut state, _) = phone(COMPACT);
    state.signin = lapsed();
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "signin-again");
    assert_eq!(
        rt.state.sent,
        vec![Intent::SubmitAddress("https://acme.example".to_owned())]
    );
    tap(&mut rt, "signin-other");
    assert_eq!(rt.state.signin, SignInStage::default());
}
