use std::fs;

use systemprompt_device_members::routines::plans::{Activity, Executor, PhaseStatus, PlanState};
use systemprompt_plans_runner::store::{
    self, PlanErrorKind, PlanLocks, append_activity, list, read_plan, update_phase, write_phase,
};

use super::support::{PLANS, phase, plan};

fn event(what: &str) -> Activity {
    Activity {
        at: "now".to_owned(),
        who: "runner".to_owned(),
        what: what.to_owned(),
        reference: None,
        message: None,
    }
}

#[test]
fn a_new_plan_is_a_draft_with_its_phases_in_order() {
    let root = tempfile::tempdir().unwrap();
    let dir = plan(root.path(), "Ship the report");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "02-check",
        &phase(Executor::Person, None),
        "check",
    )
    .unwrap();
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-write",
        &phase(Executor::Sonnet, None),
        "write",
    )
    .unwrap();
    let read = read_plan(&dir).unwrap();
    assert_eq!(read.state(), PlanState::Draft);
    assert_eq!(
        read.phases
            .iter()
            .map(|p| p.id.as_str())
            .collect::<Vec<_>>(),
        ["01-write", "02-check"]
    );
    assert!(read.phase("02").is_some());
    assert!(
        dir.file_name()
            .unwrap()
            .to_string_lossy()
            .ends_with("ship-the-report")
    );
}

#[test]
fn a_phase_update_keeps_its_body() {
    let root = tempfile::tempdir().unwrap();
    let dir = plan(root.path(), "Body");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Haiku, None),
        "the body",
    )
    .unwrap();
    update_phase(&PlanLocks::default(), &dir, "01-a", |front| {
        front.status = Some(PhaseStatus::Running);
    })
    .unwrap();
    let read = read_plan(&dir).unwrap();
    assert_eq!(read.phases[0].status(), PhaseStatus::Running);
    assert_eq!(read.phases[0].body.trim(), "the body");
}

#[test]
fn a_broken_frontmatter_names_its_line_and_column_and_the_list_still_loads() {
    let root = tempfile::tempdir().unwrap();
    let good = plan(root.path(), "Good");
    let bad = plan(root.path(), "Bad");
    fs::write(
        bad.join(store::PLAN_FILE),
        "---\nid: x\ntitle: [unclosed\n---\nbody",
    )
    .unwrap();
    let all = list(&root.path().join(PLANS));
    assert_eq!(all.plans.len(), 1);
    assert_eq!(all.plans[0].dir, good);
    assert_eq!(all.errors.len(), 1);
    let error = &all.errors[0];
    assert_eq!(error.kind, PlanErrorKind::Yaml);
    assert!(error.line.is_some_and(|line| line >= 2));
    assert!(error.column.is_some());
}

#[test]
fn an_activity_append_after_a_half_written_line_starts_a_new_one() {
    let root = tempfile::tempdir().unwrap();
    let dir = plan(root.path(), "Activity");
    append_activity(&PlanLocks::default(), &dir, &event("first")).unwrap();
    let file = dir.join("activity.jsonl");
    let mut text = fs::read_to_string(&file).unwrap();
    text.push_str("{\"at\":\"cut");
    fs::write(&file, text).unwrap();
    append_activity(&PlanLocks::default(), &dir, &event("second")).unwrap();
    let read: Vec<Activity> = fs::read_to_string(&file)
        .unwrap()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    assert_eq!(
        read.iter().map(|a| a.what.as_str()).collect::<Vec<_>>(),
        ["first", "second"]
    );
}

#[test]
fn a_name_that_leaves_the_folder_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let dir = plan(root.path(), "Escape");
    assert!(
        write_phase(
            &PlanLocks::default(),
            &dir,
            "../out",
            &phase(Executor::Haiku, None),
            "x"
        )
        .is_err()
    );
}
