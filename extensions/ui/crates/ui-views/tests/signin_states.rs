// The sign-in flow's states at every size class, brand and scheme: each
// step, each failure with its cause and next step, the field error tied to
// the field, the action above the keyboard, and core's machine reduced to
// a stage (the reduction itself is tested in signin_stages.rs).

use systemprompt_ui_views::components::notice::CONNECTION_STRIP_KEY;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{
    AddressProblem, Insets, SIGNIN_KEY, STEP_HEADING, SignInProblem, SignInStage,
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
        SignInProblem::Insecure,
        SignInProblem::NoHarnessHost,
        SignInProblem::NotEnabled,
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
fn the_mark_and_the_cards_top_hold_still_while_steps_change() {
    for (brand, dark) in matrix() {
        let mut rects = Vec::new();
        for stage in stages() {
            let mut host = SignInHost::new(brand, dark, SizeClass::Regular);
            host.stage = stage;
            let mut rt = run(host, view, REGULAR, dark);
            settle(&mut rt);
            let mark = find(&rt, "signin-mark").rect;
            let card = find(&rt, "signin-card").rect;
            rects.push((mark, [card[0], card[1], card[2]]));
        }
        for pair in rects.windows(2) {
            assert_eq!(
                pair[0], pair[1],
                "the mark or the card's top moved between steps"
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

// Why: no least height and no empty action slots: the card ends one
// padding below its actions, which is the padding above its content, at
// every step and every failure, so a short step leaves no dead gap.
#[test]
fn the_card_is_its_content_plus_padding_at_every_step() {
    for (brand, dark) in matrix() {
        for stage in stages() {
            let mut host = SignInHost::new(brand, dark, SizeClass::Regular);
            host.stage = stage.clone();
            let mut rt = run(host, view, REGULAR, dark);
            settle(&mut rt);
            let card = find(&rt, "signin-card").rect;
            let top = find(&rt, "signin-top").rect;
            let actions = band(&rt);
            let above = top[1] - card[1];
            let below = card[1] + card[3] - (actions[1] + actions[3]);
            assert!(above > 0.0, "{stage:?}: no padding above");
            assert!(
                (above - below).abs() < 0.5,
                "{stage:?}: {below} below the actions against {above} above the content"
            );
        }
    }
}

#[test]
fn at_regular_the_primary_is_label_wide_and_trailing() {
    let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
    host.stage = SignInStage::Problem(SignInProblem::Refused);
    let mut rt = run(host, view, REGULAR, false);
    settle(&mut rt);
    let actions = band(&rt);
    let retry = find(&rt, "retry").rect;
    let other = find(&rt, "other-instance").rect;
    assert!(
        retry[2] < actions[2] * 0.5,
        "the primary spans {} of {}",
        retry[2],
        actions[2]
    );
    assert!(
        (retry[1] - other[1]).abs() < 0.5,
        "the secondary sits beside the primary, not under it"
    );
    let end = (retry[0] + retry[2]).max(other[0] + other[2]);
    assert!(
        (actions[0] + actions[2] - end).abs() < 0.5,
        "the actions sit at the trailing edge"
    );
}

#[test]
fn at_compact_the_actions_span_the_page_as_touch_targets() {
    let mut host = SignInHost::new(BRAND, false, SizeClass::Compact);
    host.stage = SignInStage::Problem(SignInProblem::Refused);
    let mut rt = run(host, view, COMPACT, false);
    settle(&mut rt);
    let actions = band(&rt);
    for key in ["retry", "other-instance"] {
        let button = find(&rt, key).rect;
        assert!(
            (button[2] - actions[2]).abs() < 0.5,
            "{key} is not full width"
        );
        assert!(button[3] >= 44.0 - 0.5, "{key} is {} tall", button[3]);
    }
}

// Why: a failure is a quiet line (a muted mark and words), not a toned
// box: the notice carries no fill and no border.
#[test]
fn a_failure_is_a_quiet_line_not_a_box() {
    let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
    host.stage = SignInStage::Problem(SignInProblem::Unreachable {
        address: "acme.example".to_owned(),
    });
    let rt = run(host, view, REGULAR, false);
    let notice = find(&rt, "problem");
    assert_eq!(notice.role, "alert");
    assert!(
        notice.border_color.is_none(),
        "the notice is outlined: {:?}",
        notice.border_color
    );
    assert!(
        find(&rt, "signin-card").border_color.is_none(),
        "the card carries an outline"
    );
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

// At Regular the card's centre line sits a little above the window's
// middle, never under it, and its top holds clear of the window's top.
#[test]
fn at_regular_the_card_sits_slightly_above_the_middle() {
    for (brand, dark) in matrix() {
        let host = SignInHost::new(brand, dark, SizeClass::Regular);
        let t = host.tokens();
        let mut rt = run(host, view, REGULAR, dark);
        settle(&mut rt);
        let card = find(&rt, "signin-card").rect;
        let middle = REGULAR.1 / 2.0;
        let centre = card[1] + card[3] / 2.0;
        assert!(
            centre < middle && centre > middle - t.layout.row_tall * 3.0,
            "the card's centre {centre} against the middle {middle}"
        );
        assert!(card[1] >= t.layout.row_tall * 2.0 - 0.5, "{card:?}");
        assert!(card[1] + card[3] <= REGULAR.1, "{card:?}");
    }
}
