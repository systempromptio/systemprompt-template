//! The flows' checks the rule kinds cannot state: each keeps its step
//! budget, and the first send leaves one composer, docked, over the new
//! session.

use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_tour::{Capture, Press, Script, Step};

use super::{Screen, find};
use crate::frame_app::FrameApp;

fn script(id: &str) -> &'static Script<FrameApp> {
    match find(id).map(|s| &s.script) {
        Some(Screen::Frame(script)) => script,
        _ => panic!("no frame state {id}"),
    }
}

fn capture(id: &str) -> Capture {
    find(id)
        .unwrap_or_else(|| panic!("no state {id}"))
        .capture(BRAND_SCHEME[0])
}

// Why: an action is a press that acts (Enter, Space, Escape, a shortcut);
// moving focus and typing the words themselves are not counted.
fn actions(id: &str) -> usize {
    script(id)
        .steps
        .iter()
        .filter(|s| {
            matches!(
                s,
                Step::Press(Press::Enter | Press::Space | Press::Escape | Press::Command(_))
            )
        })
        .count()
}

#[test]
fn every_flow_keeps_its_step_budget() {
    let budgets = [
        ("first-send", 1),
        ("approve-by-key", 1),
        ("deny-by-key", 1),
        ("tool-expand-collapse", 2),
        ("scroll-return", 1),
        ("new-session-key", 1),
        ("inspector-return", 2),
    ];
    for (id, budget) in budgets {
        assert_eq!(actions(id), budget, "{id} takes {} actions", actions(id));
    }
}

fn count(got: &Capture, key: &str) -> usize {
    got.geometry
        .iter()
        .filter(|g| g.chain.last().is_some_and(|k| k == key))
        .count()
}

#[test]
fn the_first_send_leaves_one_composer_docked_over_the_session() {
    let got = capture("first-send");
    assert_eq!(count(&got, "composer-surface"), 1);
    assert_eq!(count(&got, "empty-session"), 0, "the home page is gone");
    assert_eq!(count(&got, "transcript"), 1, "the new session is open");
}
