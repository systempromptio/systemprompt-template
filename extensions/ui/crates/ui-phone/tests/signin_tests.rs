// Sign-in: every step draws one heading and its actions, a refusal is drawn
// on the step that caused it, the address and code go to the client, the
// camera scan goes to the device, and the action stays above the keyboard.

use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::{Camera, SignInProblem, SignInStage};
use systemprompt_ui_phone::{Effect, Intent};
use systemprompt_ui_tour::probe::{by_name, field, has_state, node};

use crate::support::{
    COMPACT, REGULAR, assert_labelled, assert_touch, find, has, phone, run, settle, tap, words,
};

fn stages() -> Vec<SignInStage> {
    vec![
        SignInStage::Address {
            checking: false,
            problem: None,
        },
        SignInStage::Address {
            checking: true,
            problem: None,
        },
        SignInStage::Address {
            checking: false,
            problem: Some(
                "No instance answers at that address. Check it and try again.".to_owned(),
            ),
        },
        SignInStage::Options {
            instance: "Acme".to_owned(),
            browser: true,
            pairing: true,
        },
        SignInStage::Browser {
            instance: "Acme".to_owned(),
        },
        SignInStage::Pairing {
            checking: false,
            problem: None,
        },
        SignInStage::Pairing {
            checking: false,
            problem: Some("That code has expired or was used.".to_owned()),
        },
        SignInStage::Update {
            floor: "2.0.0".to_owned(),
            running: "1.0.0".to_owned(),
            update: Some("https://apps.example/systemprompt".to_owned()),
        },
        SignInStage::Trust {
            offered: "SHA256:ab12".to_owned(),
            pinned: None,
        },
        SignInStage::Trust {
            offered: "SHA256:cd34".to_owned(),
            pinned: Some("SHA256:ab12".to_owned()),
        },
        SignInStage::Managed {
            address: "https://acme.example".to_owned(),
            checking: false,
            problem: None,
        },
        SignInStage::Restoring {
            instance: "Acme".to_owned(),
        },
        SignInStage::Problem(SignInProblem::CleartextRefused {
            address: "http://acme.example".to_owned(),
        }),
        SignInStage::Problem(SignInProblem::CertificateRefused {
            address: "https://acme.example".to_owned(),
        }),
        SignInStage::Problem(SignInProblem::Incompatible {
            missing: vec!["chat".to_owned()],
        }),
        SignInStage::Syncing,
        SignInStage::SyncFailed {
            cause: "The instance could not be reached.".to_owned(),
        },
        SignInStage::Unavailable {
            cause: "This device has no secure storage the app can keep a sign-in in.".to_owned(),
        },
    ]
}

#[test]
fn every_step_draws_one_heading_labelled_at_both_sizes() {
    let cameras = [Camera::Rationale, Camera::Scanning, Camera::Denied];
    let pairing = SignInStage::Pairing {
        checking: false,
        problem: None,
    };
    let steps = stages()
        .into_iter()
        .map(|stage| (stage, Camera::Off))
        .chain(cameras.into_iter().map(|camera| (pairing.clone(), camera)))
        .collect::<Vec<_>>();
    for (size, touch) in [(COMPACT, true), (REGULAR, false)] {
        for (stage, camera) in steps.iter().cloned() {
            let (mut state, _) = phone(size);
            state.signin = stage.clone();
            state.camera = camera;
            let rt = run(state, size, false);
            let heading = find(&rt, "signin-heading");
            assert_eq!(heading.role, "heading", "{stage:?}");
            assert_eq!(find(&rt, "signin").role, "main");
            assert!(has(&rt, "signin-mark"));
            assert_labelled(&rt);
            if touch {
                assert_touch(&rt);
            }
        }
    }
}

#[test]
fn a_refused_address_is_drawn_on_the_address_step() {
    let (mut state, _) = phone(COMPACT);
    state.signin = SignInStage::Address {
        checking: false,
        problem: Some("No instance answers at that address. Check it and try again.".to_owned()),
    };
    let rt = run(state, COMPACT, false);
    assert!(words(&rt).contains("No instance answers at that address"));
    assert!(has(&rt, "address"));
}

#[test]
fn a_refused_sign_in_step_says_why_to_a_reader_and_keeps_its_button() {
    let unreachable = "The instance could not be reached. Check the address and try again.";
    let unissued = "That code was never issued. Check it and try again.";
    let steps = [
        (
            SignInStage::Address {
                checking: false,
                problem: Some(unreachable.to_owned()),
            },
            unreachable,
            "continue",
        ),
        (
            SignInStage::Pairing {
                checking: false,
                problem: Some(unissued.to_owned()),
            },
            unissued,
            "pair",
        ),
        (
            SignInStage::Managed {
                address: "https://acme.example".to_owned(),
                checking: false,
                problem: Some(unreachable.to_owned()),
            },
            unreachable,
            "continue",
        ),
    ];
    for size in [COMPACT, REGULAR] {
        for (stage, why, action) in steps.clone() {
            let (mut state, _) = phone(size);
            state.signin = stage.clone();
            let rt = run(state, size, false);
            let tree = rt.accessibility_json();
            let reason = by_name(&tree, why)
                .unwrap_or_else(|| panic!("{stage:?}: no node says {why:?} in {tree:#}"));
            assert_eq!(field(reason, "role"), Some("alert"), "{stage:?}");
            let button = node(&tree, action);
            assert!(
                matches!(field(button, "role"), Some("button" | "default-button")),
                "{stage:?}: {action} is not a button"
            );
            assert!(
                field(button, "name").is_some_and(|n| !n.is_empty()),
                "{stage:?}: {action} has no name"
            );
            assert!(!has_state(button, "disabled"), "{stage:?}");
        }
    }
}

#[test]
fn the_address_goes_to_the_client() {
    let (mut state, _) = phone(COMPACT);
    state.address = TextEdit::new(" acme.example ");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "continue");
    assert_eq!(
        rt.state.sent,
        vec![Intent::SubmitAddress("acme.example".to_owned())]
    );
}

#[test]
fn the_options_pick_a_path() {
    let (mut state, _) = phone(COMPACT);
    state.signin = SignInStage::Options {
        instance: "Acme".to_owned(),
        browser: true,
        pairing: true,
    };
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "browser");
    tap(&mut rt, "pairing");
    assert_eq!(
        rt.state.sent,
        vec![Intent::ChooseBrowser, Intent::ChoosePairing]
    );
}

#[test]
fn the_code_is_typed_or_scanned() {
    let (mut state, platform) = phone(COMPACT);
    state.signin = SignInStage::Pairing {
        checking: false,
        problem: None,
    };
    state.pairing = TextEdit::new("KQ7-4MZ");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "pair");
    tap(&mut rt, "scan");
    assert!(
        rt.state
            .sent
            .contains(&Intent::PairingCode("KQ7-4MZ".to_owned()))
    );
    assert_eq!(rt.state.camera, Camera::Rationale);
    assert!(!platform.effects().contains(&Effect::PairingScanRequested));
    tap(&mut rt, "camera-allow");
    assert!(platform.effects().contains(&Effect::PairingScanRequested));
    rt.update(|s, _| s.pairing_scanned("AB1-2CD".to_owned()));
    rt.frame(1.0 / 60.0);
    assert!(
        rt.state
            .sent
            .contains(&Intent::PairingCode("AB1-2CD".to_owned()))
    );
}

#[test]
fn trusting_the_key_goes_to_the_client() {
    let (mut state, _) = phone(COMPACT);
    state.signin = SignInStage::Trust {
        offered: "SHA256:cd34".to_owned(),
        pinned: Some("SHA256:ab12".to_owned()),
    };
    let mut rt = run(state, COMPACT, false);
    assert!(words(&rt).contains("The instance's key changed"));
    assert!(has(&rt, "fingerprint-pinned") && has(&rt, "fingerprint"));
    assert!(words(&rt).contains("SHA256 ab12") && words(&rt).contains("SHA256 cd34"));
    tap(&mut rt, "trust");
    assert_eq!(rt.state.sent, vec![Intent::TrustKey]);
}

#[test]
fn the_action_stays_above_the_keyboard() {
    let (state, _) = phone(COMPACT);
    let mut rt = run(state, COMPACT, false);
    rt.set_keyboard_inset(320.0);
    settle(&mut rt);
    let keyboard_top = COMPACT.1 - 320.0;
    for key in ["address", "continue"] {
        let ([_, y, _, h], _) = rt.presented(key).expect("presented");
        assert!(
            y + h <= keyboard_top + 0.5,
            "{key} ends at {} under {keyboard_top}",
            y + h
        );
    }
}

#[test]
fn a_refused_camera_leaves_the_typed_code() {
    let (mut state, _) = phone(COMPACT);
    state.signin = SignInStage::Pairing {
        checking: false,
        problem: None,
    };
    state.camera = Camera::Scanning;
    let mut rt = run(state, COMPACT, false);
    rt.update(|s, _| s.pairing_refused());
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "camera-denied"));
    assert!(has(&rt, "pairing-code") && !has(&rt, "scan"));
}

#[test]
fn the_update_step_names_both_versions_and_checks_again() {
    let (mut state, _) = phone(COMPACT);
    state.instance = Some("Acme".to_owned());
    state.address = TextEdit::new("acme.example");
    state.signin = SignInStage::Update {
        floor: "2.0.0".to_owned(),
        running: "1.0.0".to_owned(),
        update: None,
    };
    let mut rt = run(state, COMPACT, false);
    let said = words(&rt);
    assert!(said.contains("Update this app to sign in"));
    assert!(said.contains("Acme needs a newer version of this app."));
    assert!(said.contains("1.0.0") && said.contains("2.0.0 or later"));
    assert!(said.contains("Ask your administrator for the update."));
    assert!(has(&rt, "update-mark") && !has(&rt, "update"));
    tap(&mut rt, "check-again");
    assert_eq!(
        rt.state.sent,
        vec![Intent::SubmitAddress("acme.example".to_owned())]
    );
}

#[test]
fn the_held_steps_act_where_they_say() {
    let (mut state, platform) = phone(COMPACT);
    state.signin = SignInStage::Update {
        floor: "2.0.0".to_owned(),
        running: "1.0.0".to_owned(),
        update: Some("https://apps.example/systemprompt".to_owned()),
    };
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "update");
    assert_eq!(
        platform.opened(),
        vec!["https://apps.example/systemprompt".to_owned()]
    );
    rt.update(|s, _| {
        s.signin = SignInStage::Managed {
            address: "https://acme.example".to_owned(),
            checking: false,
            problem: None,
        };
    });
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "continue");
    rt.update(|s, _| {
        s.signin = SignInStage::SyncFailed {
            cause: "The instance could not be reached.".to_owned(),
        };
    });
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "retry");
    assert_eq!(
        rt.state.sent,
        vec![
            Intent::SubmitAddress("https://acme.example".to_owned()),
            Intent::SyncNow
        ]
    );
    rt.update(|s, _| {
        s.signin = SignInStage::Problem(SignInProblem::CleartextRefused {
            address: "http://acme.example".to_owned(),
        });
    });
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "signin-back");
    assert_eq!(rt.state.signin, SignInStage::default());
}
