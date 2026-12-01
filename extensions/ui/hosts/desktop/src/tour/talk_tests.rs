//! The flows' checks the rule kinds cannot state: each keeps its step
//! budget.

use systemprompt_ui_tour::{Press, Script, Step};

use super::{Screen, find};
use crate::frame_app::FrameApp;

fn script(id: &str) -> &'static Script<FrameApp> {
    match find(id).map(|s| &s.script) {
        Some(Screen::Frame(script)) => script,
        _ => panic!("no frame state {id}"),
    }
}

// Why: an action is a press that acts (Enter, Space, Escape, a shortcut);
// moving focus and typing are not counted, and a letter the held request
// answers to (D, ], [) is typed like any other.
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
        ("approve-by-key", 1),
        ("deny-by-key", 0),
        ("deny-with-reason", 1),
        ("escape-never-denies", 1),
        ("queue-step", 0),
        ("tool-expand-collapse", 2),
        ("scroll-return", 1),
        ("new-session-key", 1),
    ];
    for (id, budget) in budgets {
        assert_eq!(actions(id), budget, "{id} takes {} actions", actions(id));
    }
}
