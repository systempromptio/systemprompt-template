//! The plans panel's Run next and approval in the window: Run next hands the
//! runner a one-phase scope, an approval names the signed-in person and
//! reaches the runner's handle, and with no one signed in it is answered
//! Withheld.

use std::fs;
use std::path::{Path, PathBuf};

use systemprompt_device::view::AccountStatus;
use systemprompt_device_members::routines::plans::{PlanFront, PlanLevel};
use systemprompt_device_members::routines::write_plan_front;
use systemprompt_plans_runner::verify::load_approval;
use systemprompt_plans_runner::{PlanRunScope, PlansHandle};
use systemprompt_ui_views::plans::PlansPanelIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::Effect;
use super::super::scheduled::desks::{self, DesksEffect};
use super::super::scheduled::plans::{
    HandleRunner, PlanRunMode, PlanRunner, PlansDesk, PlansEffect, carry_with, scope_of,
};
use super::{account, app, signed_in};
use systemprompt_device_members::routines::config::RoutinesConfig;

const PLAN: &str = "2026-12-approve";
const PERSON: &str = "ada@acme.example";

struct Work(PathBuf);

impl Drop for Work {
    fn drop(&mut self) {
        // Why: discard-ok: a temporary folder left behind harms no test.
        let _gone = fs::remove_dir_all(&self.0);
    }
}

fn active_plan() -> (Work, PathBuf) {
    let root = std::env::temp_dir().join(format!("plans-lane-{}", uuid::Uuid::new_v4()));
    let dir = root.join(RoutinesConfig::dynwork().plans_dir).join(PLAN);
    let phase = dir.join("phases/01-check");
    fs::create_dir_all(&phase).unwrap_or_else(|e| panic!("{e}"));
    let front = PlanFront {
        id: PLAN.to_owned(),
        title: "Approve a check".to_owned(),
        conversation: "ses_1".to_owned(),
        level: PlanLevel::Simple,
        created: "2026-12-02T09:00:00Z".to_owned(),
        created_by: "ai".to_owned(),
        activated: Some("2026-12-02T09:05:00Z".to_owned()),
        activated_by: Some("user".to_owned()),
        paused: None,
        cancelled: None,
    };
    write_plan_front(&dir, &front, "The plan.\n").unwrap_or_else(|e| panic!("{e}"));
    fs::write(dir.join("goal.md"), "Check it").unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        phase.join("phase.md"),
        "---\ntitle: Check it\nexecutor: opus\nstatus: blocked\n---\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    (Work(root), dir)
}

fn opened(work: &Path) -> PlansDesk {
    let mut desk = PlansDesk::default();
    desk.panel.runner = true;
    for effect in desk.show(work.to_path_buf()) {
        desk.on_event(carry_with(effect, None));
    }
    desk.on_panel(PlansPanelIntent::Open(RowRef(PLAN.to_owned())));
    desk
}

fn approve_press() -> PlansPanelIntent {
    PlansPanelIntent::ApproveStep(RowRef("01-check".to_owned()))
}

#[test]
fn run_next_passes_the_step_scope() {
    assert_eq!(scope_of(&PlanRunMode::Next), PlanRunScope::NextPhase);
    assert_eq!(scope_of(&PlanRunMode::All), PlanRunScope::All);
    assert_eq!(
        scope_of(&PlanRunMode::From("02-check".to_owned())),
        PlanRunScope::All
    );
}

#[test]
fn approving_a_changed_check_records_the_signed_in_person() {
    let (held, dir) = active_plan();
    let mut accounts = account(AccountStatus::SignedIn);
    accounts.accounts[0].user = Some(PERSON.to_owned());
    let mut app = app(accounts);
    app.take_effects();
    app.desks.plans = opened(&held.0);
    desks::plans_panel(&mut app, approve_press());
    let approve = app
        .take_effects()
        .into_iter()
        .find_map(|effect| match effect {
            Effect::Desks(DesksEffect::Plans(effect @ PlansEffect::Approve { .. })) => Some(effect),
            _ => None,
        });
    let Some(approve) = approve else {
        panic!("the window hands the approval to the runner");
    };
    assert_eq!(
        approve,
        PlansEffect::Approve {
            dir: dir.clone(),
            by: PERSON.to_owned(),
        }
    );
    let state = Work(std::env::temp_dir().join(format!("plans-state-{}", uuid::Uuid::new_v4())));
    let plans = PlansHandle::default();
    plans.attach_state(state.0.clone());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    let runner = HandleRunner {
        plans,
        runtime: runtime.handle().clone(),
    };
    let runner: &dyn PlanRunner = &runner;
    app.desks.plans.on_event(carry_with(approve, Some(runner)));
    assert_eq!(app.desks.plans.panel.fault, None);
    let kept = load_approval(&state.0, &dir).unwrap_or_else(|| panic!("no approval kept"));
    assert_eq!(kept.by, PERSON);
}

#[test]
fn approve_without_account_is_withheld() {
    let (held, _dir) = active_plan();
    let mut app = signed_in();
    app.desks.plans = opened(&held.0);
    desks::plans_panel(&mut app, approve_press());
    let sent = app
        .take_effects()
        .into_iter()
        .any(|effect| matches!(effect, Effect::Desks(DesksEffect::Plans(_))));
    assert!(!sent, "no approval leaves the window without a person");
    assert!(app.desks.plans.panel.withheld);
}
