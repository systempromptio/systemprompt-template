// The sign-in flow's states at every size class, brand and scheme: each
// step, each failure with its cause and next step, the field error tied to
// the field, the action above the keyboard, and core's machine reduced to
// a stage.

use systemprompt_harness::client::core::Phase;
use systemprompt_harness::client::sign_in::{SignInFault, SignInState, SignInStep};
use systemprompt_ui_views::components::notice::CONNECTION_STRIP_KEY;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{
    AddressProblem, Insets, SIGNIN_KEY, STEP_HEADING, SignInProblem, SignInStage, stage_from,
};

use crate::signin_host::{SignInHost, view};
use crate::views_support::{
    BRAND, COMPACT, REGULAR, assert_state, assert_still, find, has, matrix, run, settle, sizes,
};

fn problems() -> Vec<SignInProblem> {
    vec![
        SignInProblem::Unreachable {
            address: "acme.example".to_owned(),
        },
        SignInProblem::Refused,
        SignInProblem::CodeExpired,
        SignInProblem::Offline,
        SignInProblem::Incompatible,
        SignInProblem::RateLimited,
        SignInProblem::Unexpected,
    ]
}

pub fn stages() -> Vec<SignInStage> {
    let mut all = vec![
        SignInStage::Welcome,
        SignInStage::Instance {
            checking: false,
            problem: None,
        },
        SignInStage::Instance {
            checking: true,
            problem: None,
        },
        SignInStage::Instance {
            checking: false,
            problem: Some(AddressProblem::NotAnInstance),
        },
        SignInStage::Browser {
            instance: "Production".to_owned(),
            waiting: false,
            code: None,
        },
        SignInStage::Browser {
            instance: "Production".to_owned(),
            waiting: true,
            code: Some("KQ7-4MZ".to_owned()),
        },
        SignInStage::Success {
            instance: "Production".to_owned(),
        },
    ];
    all.extend(problems().into_iter().map(SignInStage::Problem));
    all
}

#[test]
fn every_step_draws_labelled_in_reading_order_at_every_size() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for stage in stages() {
                let mut host = SignInHost::new(brand, dark, size);
                host.stage = stage.clone();
                let rt = run(host, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                let heading = find(&rt, STEP_HEADING);
                assert_eq!(heading.role, "heading", "{stage:?}");
                assert_eq!(heading.level, Some(1));
                assert!(has(&rt, "signin-mark"), "the mark shows on {stage:?}");
                assert_eq!(find(&rt, SIGNIN_KEY).role, "main");
            }
        }
    }
}

#[test]
fn the_mark_and_the_surface_hold_still_while_steps_change() {
    for (brand, dark) in matrix() {
        let mut rects = Vec::new();
        for stage in stages() {
            let mut host = SignInHost::new(brand, dark, SizeClass::Regular);
            host.stage = stage;
            let mut rt = run(host, view, REGULAR, dark);
            settle(&mut rt);
            let mark = find(&rt, "signin-mark").rect;
            let card = find(&rt, "signin-card").rect;
            rects.push((mark, card));
        }
        for pair in rects.windows(2) {
            assert_eq!(
                pair[0], pair[1],
                "the mark or the surface moved between steps"
            );
        }
    }
}

#[test]
fn every_failure_says_its_cause_and_its_next_step() {
    for problem in problems() {
        let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
        host.stage = SignInStage::Problem(problem.clone());
        let rt = run(host, view, REGULAR, false);
        if problem == SignInProblem::Offline {
            assert!(
                has(&rt, CONNECTION_STRIP_KEY),
                "offline is the connection strip"
            );
            assert!(!has(&rt, "problem"));
        } else {
            let alert = find(&rt, "problem");
            assert_eq!(alert.role, "alert", "{problem:?}");
            let words = alert.description.unwrap_or_default();
            assert!(words.matches(". ").count() >= 1, "{problem:?}: {words}");
        }
        assert!(has(&rt, "retry") && has(&rt, "other-instance"));
    }
}

#[test]
fn an_address_problem_is_said_on_its_field() {
    let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
    host.stage = SignInStage::Instance {
        checking: false,
        problem: Some(AddressProblem::NotAnInstance),
    };
    let rt = run(host, view, REGULAR, false);
    let field = find(&rt, "address");
    assert!(
        field
            .description
            .as_deref()
            .is_some_and(|d| d.contains("No instance answers")),
        "the error is the field's description: {:?}",
        field.description
    );
}

#[test]
fn at_compact_the_primary_action_sits_above_the_keyboard() {
    let keyboard = 320.0;
    for stage in stages() {
        let mut host = SignInHost::new(BRAND, false, SizeClass::Compact);
        host.stage = stage.clone();
        host.insets = Insets {
            keyboard,
            safe_bottom: 34.0,
        };
        let mut rt = run(host, view, COMPACT, false);
        settle(&mut rt);
        let actions = rt
            .elements()
            .into_iter()
            .find(|e| {
                !e.exiting
                    && e.key
                        .as_deref()
                        .is_some_and(|k| k.starts_with("signin-actions-"))
            })
            .unwrap_or_else(|| panic!("no actions on {stage:?}"));
        let bottom = actions.rect[1] + actions.rect[3];
        assert!(
            bottom <= COMPACT.1 - keyboard + 0.5,
            "{stage:?}: actions end at {bottom}"
        );
    }
}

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
        fault(SignInFault::NotAnInstance),
        SignInStage::Instance {
            checking: false,
            problem: Some(AddressProblem::NotAnInstance)
        }
    );
}

// Why: the primary action is the first slot of the action band; the band
// holding one rect on every step is the primary holding one position.
fn band<S: 'static>(rt: &systemprompt_ui_views::components::theme::rune::Runtime<S>) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| {
            !e.exiting
                && e.key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("signin-actions-"))
        })
        .map(|e| e.rect)
        .unwrap_or_else(|| panic!("no action band"))
}

#[test]
fn the_primary_action_holds_one_place_across_every_step_at_every_size() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let mut bands = Vec::new();
            for stage in stages() {
                let mut host = SignInHost::new(brand, dark, size);
                host.stage = stage.clone();
                let mut rt = run(host, view, window, dark);
                settle(&mut rt);
                bands.push((stage, band(&rt)));
            }
            for pair in bands.windows(2) {
                let (a, b) = (&pair[0], &pair[1]);
                for i in 0..4 {
                    assert!(
                        (a.1[i] - b.1[i]).abs() < 0.5,
                        "{size:?}: the actions moved from {:?} {:?} to {:?} {:?}",
                        a.0,
                        a.1,
                        b.0,
                        b.1
                    );
                }
            }
        }
    }
}

#[test]
fn at_compact_the_actions_follow_the_copy() {
    let mut host = SignInHost::new(BRAND, false, SizeClass::Compact);
    host.stage = SignInStage::Welcome;
    let mut rt = run(host, view, COMPACT, false);
    settle(&mut rt);
    let actions = band(&rt);
    assert!(
        actions[1] + actions[3] < COMPACT.1 * 0.8,
        "the actions sit with the copy, not at the foot: {actions:?}"
    );
}
