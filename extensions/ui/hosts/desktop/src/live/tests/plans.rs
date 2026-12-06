//! The plans panel over a conversation's plan files: a draft is listed with
//! its phases' states, approved, paused and resumed.

use std::fs;
use std::path::PathBuf;

use systemprompt_device_members::routines::config::RoutinesConfig;
use systemprompt_device_members::routines::plans::{PlanFront, PlanLevel};
use systemprompt_device_members::routines::{read_plan_front, write_plan_front};
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::plans::{PlanStanding, PlanStepStatus, PlansPanelIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::scheduled::plans::{PlansDesk, PlansEffect, carry_with};

struct Work(PathBuf);

impl Drop for Work {
    fn drop(&mut self) {
        // Why: discard-ok: a temporary folder left behind harms no test.
        let _gone = fs::remove_dir_all(&self.0);
    }
}

fn write(path: PathBuf, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("{e}"));
    }
    fs::write(path, text).unwrap_or_else(|e| panic!("{e}"));
}

fn work() -> (Work, PathBuf) {
    let root = std::env::temp_dir().join(format!("plans-{}", uuid::Uuid::new_v4()));
    let dir = root
        .join(RoutinesConfig::dynwork().plans_dir)
        .join("2026-12-release");
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let front = PlanFront {
        id: "2026-12-release".to_owned(),
        title: "Ship the release".to_owned(),
        conversation: "ses_1".to_owned(),
        level: PlanLevel::Medio,
        created: "2026-12-02T09:00:00Z".to_owned(),
        created_by: "ai".to_owned(),
        activated: None,
        activated_by: None,
        paused: None,
        cancelled: None,
    };
    write_plan_front(&dir, &front, "The plan.\n").unwrap_or_else(|e| panic!("{e}"));
    write(dir.join("goal.md"), "Ship 1.0");
    write(
        dir.join("phases/01-build/phase.md"),
        "---\ntitle: Build it\nexecutor: here\nstatus: done\n---\n",
    );
    write(
        dir.join("phases/02-tag/phase.md"),
        "---\ntitle: Tag it\nexecutor: person\n---\n",
    );
    (Work(root), dir)
}

fn apply(desk: &mut PlansDesk, effects: Vec<PlansEffect>) {
    for effect in effects {
        desk.on_event(carry_with(effect, None));
    }
}

#[test]
fn a_draft_plan_is_listed_with_its_phases_and_approved() {
    let (held, dir) = work();
    let mut desk = PlansDesk::default();
    let listed = desk.show(held.0.clone());
    apply(&mut desk, listed);
    assert_eq!(desk.panel.load, PageLoad::Ready);
    assert_eq!(desk.panel.plans.len(), 1);
    let plan = &desk.panel.plans[0];
    assert_eq!(plan.standing, PlanStanding::Draft);
    assert_eq!((plan.done, plan.total), (1, 2));

    let open = desk.on_panel(PlansPanelIntent::Open(RowRef("2026-12-release".to_owned())));
    assert_eq!(open, Vec::new());
    let detail = desk
        .panel
        .open
        .clone()
        .unwrap_or_else(|| panic!("the plan opens"));
    assert_eq!(detail.goal, "Ship 1.0");
    let states: Vec<_> = detail.steps.iter().map(|s| s.status).collect();
    assert_eq!(states, [PlanStepStatus::Done, PlanStepStatus::Pending]);

    let approve = desk.on_panel(PlansPanelIntent::Activate);
    assert!(desk.panel.busy);
    apply(&mut desk, approve);
    assert!(!desk.panel.busy);
    assert_eq!(desk.panel.fault, None);
    let standing = desk.panel.open.as_ref().map(|p| p.summary.standing);
    assert_eq!(standing, Some(PlanStanding::Active));
    let (front, body) = read_plan_front(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert!(front.is_activated());
    assert_eq!(body, "The plan.\n");
}

#[test]
fn an_approved_plan_pauses_resumes_and_a_second_approval_is_refused() {
    let (held, _dir) = work();
    let mut desk = PlansDesk::default();
    let listed = desk.show(held.0.clone());
    apply(&mut desk, listed);
    desk.on_panel(PlansPanelIntent::Open(RowRef("2026-12-release".to_owned())));
    let approve = desk.on_panel(PlansPanelIntent::Activate);
    apply(&mut desk, approve);
    let pause = desk.on_panel(PlansPanelIntent::Pause);
    apply(&mut desk, pause);
    let standing = |d: &PlansDesk| d.panel.open.as_ref().map(|p| p.summary.standing);
    assert_eq!(standing(&desk), Some(PlanStanding::Paused));
    let resume = desk.on_panel(PlansPanelIntent::Pause);
    apply(&mut desk, resume);
    assert_eq!(standing(&desk), Some(PlanStanding::Active));
    let again = desk.on_panel(PlansPanelIntent::Activate);
    apply(&mut desk, again);
    assert!(
        desk.panel.fault.is_some(),
        "an active plan is not approved twice"
    );
}

#[test]
fn a_folder_with_no_plans_reads_empty() {
    let root = std::env::temp_dir().join(format!("plans-{}", uuid::Uuid::new_v4()));
    let mut desk = PlansDesk::default();
    let listed = desk.show(root);
    apply(&mut desk, listed);
    assert_eq!(desk.panel.load, PageLoad::Empty);
}
