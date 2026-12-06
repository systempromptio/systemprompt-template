use systemprompt_device_members::routines::plans::{
    DecisionHow, DecisionOption, DecisionStatus, Executor,
};
use systemprompt_plans_runner::decisions::{
    Answer, Ask, Decide, answer, answers_for, ask, decide, held_question, next_number, slug,
};
use systemprompt_plans_runner::store::{PlanLocks, read_plan, write_phase};

use super::support::{phase, plan};

fn options(labels: &[&str]) -> Vec<DecisionOption> {
    labels
        .iter()
        .map(|label| DecisionOption {
            label: (*label).to_owned(),
            detail: None,
        })
        .collect()
}

#[test]
fn slugs_are_folder_safe() {
    assert_eq!(slug("Ship the Report, now!"), "ship-the-report-now");
    assert_eq!(slug("   "), "plan");
}

#[test]
fn decisions_are_numbered_and_a_blocking_one_holds_its_phase() {
    let root = tempfile::tempdir().unwrap();
    let dir = plan(root.path(), "Decide");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Sonnet, None),
        "x",
    )
    .unwrap();
    assert_eq!(next_number(&dir), 1);
    let first = ask(
        &PlanLocks::default(),
        &dir,
        &Ask {
            question: "Which colour?".to_owned(),
            options: options(&["red", "blue"]),
            phase: None,
            blocks: Some("01".to_owned()),
            to: None,
        },
        "t",
    )
    .unwrap();
    assert_eq!(first.file, "001-which-colour.md");
    let second = decide(
        &PlanLocks::default(),
        &dir,
        &Decide {
            question: "Font".to_owned(),
            answer: "serif".to_owned(),
            phase: Some("01-a".to_owned()),
            review: true,
        },
        "t",
    )
    .unwrap();
    assert_eq!(second.front.id, 2);
    let read = read_plan(&dir).unwrap();
    assert_eq!(
        held_question(&read, "01-a").as_deref(),
        Some("Which colour?")
    );
    let answered = answer(
        &PlanLocks::default(),
        &dir,
        &Answer {
            file: &first.file,
            text: "blue",
            how: DecisionHow::Option,
        },
        "t2",
    )
    .unwrap();
    assert_eq!(answered.front.status, DecisionStatus::Answered);
    assert_eq!(answered.front.rejected, vec!["red".to_owned()]);
    let read = read_plan(&dir).unwrap();
    assert_eq!(held_question(&read, "01-a"), None);
    let answers = answers_for(&read, "01-a");
    assert!(answers.contains("Which colour?: blue") && answers.contains("Font: serif"));
}

#[test]
fn a_broken_decision_still_holds_its_number() {
    let root = tempfile::tempdir().unwrap();
    let dir = plan(root.path(), "Numbers");
    std::fs::create_dir_all(dir.join("decisions")).unwrap();
    std::fs::write(dir.join("decisions/007-broken.md"), "not a front").unwrap();
    assert_eq!(next_number(&dir), 8);
}
