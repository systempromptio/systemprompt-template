// The dynwork.plans RPC (DynWork's server-plugin plans/definition.ts) and
// its native counterparts: each method names the handle call, store read or
// host change that answers it, and the changed event is the handle's change
// feed.

use systemprompt_device_members::routines::plans::DecisionHow;
use systemprompt_plans_runner::decisions::{Ask, ask};
use systemprompt_plans_runner::handle::{ChangeKind, PlansHandle};
use systemprompt_plans_runner::store::PlanLocks;
use systemprompt_plans_runner::{files, now, store, verify};

use super::support::plan;

const METHODS: [(&str, &str); 16] = [
    ("status", "PlansHandle::available"),
    ("list", "store::list"),
    ("get", "store::read_plan"),
    ("file", "host: scheduled/plans/files.rs PlansEffect::Read"),
    ("tree", "files::snapshot"),
    ("changes", "PlansHandle::changes"),
    ("answer", "PlansHandle::answer"),
    ("checks", "verify::checks_of"),
    ("activate", "PlansHandle::activate"),
    ("approve", "PlansHandle::approve"),
    ("run", "PlansHandle::run_scoped"),
    ("pause", "host: scheduled/plans/files.rs PlanChange::Pause"),
    (
        "cancel",
        "host: scheduled/plans/files.rs PlanChange::Cancel",
    ),
    ("phaseDone", "PlansHandle::finish"),
    ("retry", "PlansHandle::retry"),
    (
        "cancelPhase",
        "host: scheduled/plans/files.rs PlanChange::Phase",
    ),
];

fn answers<T>(_call: T) {}

#[test]
fn every_rpc_method_has_a_native_counterpart() {
    answers(PlansHandle::available);
    answers(store::list);
    answers(store::read_plan);
    answers(files::snapshot);
    answers(PlansHandle::changes);
    answers(PlansHandle::answer);
    answers(verify::checks_of);
    answers(PlansHandle::activate);
    answers(PlansHandle::approve);
    answers(PlansHandle::run_scoped);
    answers(PlansHandle::finish);
    answers(PlansHandle::retry);
    let names: Vec<&str> = METHODS.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names,
        [
            "status",
            "list",
            "get",
            "file",
            "tree",
            "changes",
            "answer",
            "checks",
            "activate",
            "approve",
            "run",
            "pause",
            "cancel",
            "phaseDone",
            "retry",
            "cancelPhase",
        ]
    );
    assert!(
        METHODS
            .iter()
            .all(|(_, counterpart)| !counterpart.is_empty())
    );
}

#[test]
fn an_answer_emits_the_changed_event() {
    let project = tempfile::tempdir().unwrap();
    let dir = plan(project.path(), "Asked");
    let asked = ask(
        &PlanLocks::default(),
        &dir,
        &Ask {
            question: "Which format?".to_owned(),
            options: Vec::new(),
            phase: None,
            blocks: None,
            to: None,
        },
        &now(),
    )
    .unwrap();
    let handle = PlansHandle::default();
    let mut changes = handle.changes();
    handle
        .answer(&dir, &asked.file, "CSV", DecisionHow::Text)
        .unwrap();
    let change = changes.try_recv().unwrap();
    assert_eq!(change.kind, ChangeKind::Answered);
    assert_eq!(change.dir, dir);
}
