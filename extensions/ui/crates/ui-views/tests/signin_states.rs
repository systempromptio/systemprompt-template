// The sign-in flow's states at every size class, brand and scheme: each
// step, each failure with its cause and next step, the field error tied to
// the field, the action above the keyboard, and core's machine reduced to
// a stage (the reduction itself is tested in signin_stages.rs).

use systemprompt_ui_views::components::notice::CONNECTION_STRIP_KEY;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{
    AddressProblem, COLUMN_KEY, Insets, SIGNIN_KEY, STEP_HEADING, SignInProblem, SignInStage,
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
        SignInProblem::UpdateFailed {
            reason: "The update could not be downloaded. Check your connection and try again."
                .to_owned(),
        },
    ]
}

pub(crate) fn stages() -> Vec<SignInStage> {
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
fn the_mark_and_the_columns_top_hold_still_while_steps_change() {
    for (brand, dark) in matrix() {
        let mut rects = Vec::new();
        for stage in stages() {
            let mut host = SignInHost::new(brand, dark, SizeClass::Regular);
            host.stage = stage;
            let mut rt = run(host, view, REGULAR, dark);
            settle(&mut rt);
            let emblem = find(&rt, "signin-mark").rect;
            let column = find(&rt, COLUMN_KEY).rect;
            rects.push((emblem, [column[0], column[1], column[2]]));
        }
        for pair in rects.windows(2) {
            assert_eq!(
                pair[0], pair[1],
                "the mark or the column's top moved between steps"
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
            ..Insets::default()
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
        .map_or_else(|| panic!("no action band"), |e| e.rect)
}

// Why: no least height and no empty action slots: the column starts at
// its step's copy and ends at its actions, at every step and every
// failure, so a short step leaves no dead gap.
#[test]
fn the_column_is_its_content_and_actions_at_every_step() {
    for (brand, dark) in matrix() {
        for stage in stages() {
            let mut host = SignInHost::new(brand, dark, SizeClass::Regular);
            host.stage = stage.clone();
            let mut rt = run(host, view, REGULAR, dark);
            settle(&mut rt);
            let column = find(&rt, COLUMN_KEY).rect;
            let heading = find(&rt, STEP_HEADING).rect;
            let actions = band(&rt);
            assert!(
                (heading[1] - column[1]).abs() < 0.5,
                "{stage:?}: the column starts above its heading"
            );
            assert!(
                (column[1] + column[3] - (actions[1] + actions[3])).abs() < 0.5,
                "{stage:?}: the column runs past its actions"
            );
        }
    }
}

// Why: at Regular the actions are one row, as a native dialog's: the way
// back at the leading end, the primary at the trailing end, neither
// stretched to the column.
#[test]
fn at_regular_the_actions_sit_in_one_row_primary_trailing() {
    let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
    host.stage = SignInStage::Problem(SignInProblem::Refused);
    let mut rt = run(host, view, REGULAR, false);
    settle(&mut rt);
    let actions = band(&rt);
    let retry = find(&rt, "retry").rect;
    let other = find(&rt, "other-instance").rect;
    for (key, button) in [("retry", retry), ("other-instance", other)] {
        assert!(
            button[2] < actions[2] - 0.5,
            "{key} spans the column: {} of {}",
            button[2],
            actions[2]
        );
    }
    assert!(
        (retry[0] + retry[2] - (actions[0] + actions[2])).abs() < 0.5,
        "the primary ends the row"
    );
    assert!(
        (other[0] - actions[0]).abs() < 0.5,
        "the way back starts the row"
    );
    assert!(
        (other[1] + other[3] / 2.0 - (retry[1] + retry[3] / 2.0)).abs() < 0.5,
        "the actions share a row"
    );
}

// Why: trying again cannot cure a version the instance refuses, so an
// incompatible instance leads with another instance.
#[test]
fn an_incompatible_instance_leads_with_another_instance() {
    let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
    host.stage = SignInStage::Problem(SignInProblem::Incompatible);
    let mut rt = run(host, view, REGULAR, false);
    settle(&mut rt);
    let actions = band(&rt);
    let other = find(&rt, "other-instance").rect;
    assert!(
        (other[0] + other[2] - (actions[0] + actions[2])).abs() < 0.5,
        "another instance is the primary"
    );
    assert_eq!(find(&rt, "retry").label.as_deref(), Some("Check again"));
}

// Why: an update in flight has nothing to press; it says how far it is and
// that the app restarts by itself.
#[test]
fn an_update_in_flight_says_how_far_it_is_and_offers_nothing() {
    for percent in [None, Some(42)] {
        let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
        host.stage = SignInStage::Updating { percent };
        let mut rt = run(host, view, REGULAR, false);
        settle(&mut rt);
        assert!(has(&rt, "updating"));
        assert!(!has(&rt, "retry") && !has(&rt, "other-instance"));
    }
}

#[test]
fn below_the_minimum_the_two_versions_sit_side_by_side() {
    for update in [true, false] {
        let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
        host.stage = SignInStage::BelowMinimum {
            running: "0.70.0".to_owned(),
            floor: "0.72.0".to_owned(),
            update,
        };
        let mut rt = run(host, view, REGULAR, false);
        settle(&mut rt);
        assert!(!has(&rt, "problem"), "no toned callout");
        let app = find(&rt, "this-app");
        let floor = find(&rt, "instance-accepts");
        assert_eq!(app.label.as_deref(), Some("This app: 0.70.0"));
        assert_eq!(
            floor.label.as_deref(),
            Some("Instance accepts: 0.72.0 or later")
        );
        assert!(
            (app.rect[1] - floor.rect[1]).abs() < 0.5 && floor.rect[0] > app.rect[0],
            "the facts sit side by side"
        );
        assert_eq!(has(&rt, "update"), update);
        assert_eq!(has(&rt, "ask-admin"), !update);
        assert_eq!(has(&rt, "retry"), !update);
        assert!(has(&rt, "other-instance"));
    }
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
        find(&rt, COLUMN_KEY).border_color.is_none(),
        "the column carries an outline"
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

// At Regular the column's centre line sits a little above the window's
// middle, never under it, and its top holds clear of the window's top.
#[test]
fn at_regular_the_column_sits_slightly_above_the_middle() {
    for (brand, dark) in matrix() {
        let host = SignInHost::new(brand, dark, SizeClass::Regular);
        let t = host.tokens();
        let mut rt = run(host, view, REGULAR, dark);
        settle(&mut rt);
        let column = find(&rt, COLUMN_KEY).rect;
        let middle = REGULAR.1 / 2.0;
        let centre = column[1] + column[3] / 2.0;
        assert!(
            centre < middle && centre > t.layout.row_tall.mul_add(-4.0, middle),
            "the column's centre {centre} against the middle {middle}"
        );
        assert!(
            column[1] >= t.layout.row_tall.mul_add(2.0, -0.5),
            "{column:?}"
        );
        assert!(column[1] + column[3] <= REGULAR.1, "{column:?}");
    }
}

// Why: while an address is being checked, or after the person edits the
// text a field error was found in, the host draws the step with no problem,
// and the field then carries no stale error.
#[test]
fn a_step_with_no_problem_leaves_the_field_without_an_error() {
    for checking in [true, false] {
        let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
        host.stage = SignInStage::Instance {
            checking,
            problem: None,
        };
        let rt = run(host, view, REGULAR, false);
        let field = find(&rt, "address");
        assert!(
            !field
                .description
                .as_deref()
                .is_some_and(|d| d.contains("No instance answers")),
            "checking={checking}: {:?}",
            field.description
        );
    }
}
