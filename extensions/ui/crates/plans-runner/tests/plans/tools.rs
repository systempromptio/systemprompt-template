use std::path::PathBuf;
use std::sync::Arc;

use serde_json::json;
use systemprompt_engine::run::extension::EngineExtension;
use systemprompt_plans_runner::store::{PlanLocks, list, read_plan};
use systemprompt_plans_runner::tools::run::{At, run};
use systemprompt_plans_runner::tools::{PERMISSION, PlanTool, PlanToolKind, PlansEngine};

use super::support::PLANS;

fn tool(kind: PlanToolKind) -> PlanTool {
    PlanTool {
        kind,
        plans: PathBuf::from(PLANS),
        locks: Arc::default(),
    }
}

#[test]
fn the_engine_offers_every_plan_tool_under_its_permission() {
    let engine = PlansEngine {
        plans: PathBuf::from(PLANS),
        locks: Arc::default(),
    };
    let names: Vec<String> = engine
        .tools()
        .iter()
        .map(|tool| tool.tool.name().to_owned())
        .collect();
    assert_eq!(
        names,
        [
            "plan_create",
            "plan_update",
            "plan_status",
            "plan_ask",
            "plan_decide",
            "plan_phase_write",
            "plan_phase_remove"
        ]
    );
    assert!(
        engine
            .tools()
            .iter()
            .all(|tool| tool.permission == PERMISSION && !tool.asks_itself)
    );
}

#[test]
fn the_agent_creates_a_draft_writes_phases_and_reads_its_status() {
    let root = tempfile::tempdir().unwrap();
    let at = At {
        cwd: root.path(),
        conversation: "ses_x",
    };
    let created = run(
        &tool(PlanToolKind::Create),
        json!({"title": "Launch", "goal": "ship it"}),
        at,
    )
    .unwrap();
    let name = created.title;
    run(&tool(PlanToolKind::PhaseWrite), json!({"plan": name, "phase": "01-build", "executor": "sonnet", "verify": {"kind": "command", "run": "true"}, "body": "build"}), at).unwrap();
    run(
        &tool(PlanToolKind::Ask),
        json!({"plan": name, "question": "Which day?", "blocks": "01"}),
        at,
    )
    .unwrap();
    let status = run(&tool(PlanToolKind::Status), json!({}), at).unwrap();
    assert!(
        status.output.contains("01-build pending")
            && status.output.contains("pending decisions: 1")
    );
    let plans = list(&root.path().join(PLANS));
    assert_eq!(plans.plans[0].front.conversation, "ses_x");
}

#[test]
fn only_a_draft_changes_and_a_command_check_needs_its_command() {
    let root = tempfile::tempdir().unwrap();
    let at = At {
        cwd: root.path(),
        conversation: "ses_x",
    };
    let name = run(
        &tool(PlanToolKind::Create),
        json!({"title": "Locked", "goal": "g"}),
        at,
    )
    .unwrap()
    .title;
    let empty = run(
        &tool(PlanToolKind::PhaseWrite),
        json!({"plan": name, "phase": "01-a", "executor": "haiku", "verify": {"kind": "command"}, "body": "b"}),
        at,
    );
    assert!(empty.is_err());
    let dir = root.path().join(PLANS).join(&name);
    systemprompt_plans_runner::store::update_plan(&PlanLocks::default(), &dir, |front| {
        front.activated = Some("now".to_owned());
    })
    .unwrap();
    let late = run(
        &tool(PlanToolKind::Update),
        json!({"plan": name, "body": "new"}),
        at,
    );
    assert!(late.is_err());
    assert_eq!(read_plan(&dir).unwrap().body.trim(), "");
    assert!(
        run(
            &tool(PlanToolKind::Status),
            json!({"plan": "../escape"}),
            at
        )
        .is_err()
    );
}
