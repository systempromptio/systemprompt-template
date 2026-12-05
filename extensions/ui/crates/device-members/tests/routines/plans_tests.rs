//! Conversation plans: the frontmatter split, the state derived from a plan's
//! facts, and the person's changes.

use serde_json::json;
use systemprompt_device_members::routines::plans::{
    DecisionFront, PhaseFront, PhaseStatus, PlanChangeError, PlanFacts, PlanFront, PlanState,
    plan_state, split_front,
};

use super::TestResult;

fn front(activated: bool) -> Result<PlanFront, serde_json::Error> {
    let mut value = json!({
        "id": "p1", "title": "Ship it", "conversation": "ses-1", "level": "medio",
        "created": "2026-12-01T10:00:00Z", "created_by": "ai"
    });
    if activated {
        value["activated"] = json!("2026-12-01T11:00:00Z");
        value["activated_by"] = json!("Ed");
    }
    serde_json::from_value(value)
}

fn decision(status: &str, blocks: Option<&str>) -> Result<DecisionFront, serde_json::Error> {
    serde_json::from_value(
        json!({ "id": 1, "status": status, "question": "Which?", "blocks": blocks }),
    )
}

fn phases(list: &[(&str, PhaseStatus)]) -> Vec<(String, PhaseStatus)> {
    list.iter()
        .map(|(id, status)| ((*id).to_owned(), *status))
        .collect()
}

fn state(
    front: &PlanFront,
    list: &[(&str, PhaseStatus)],
    decisions: &[DecisionFront],
) -> PlanState {
    plan_state(PlanFacts {
        front,
        phases: &phases(list),
        decisions,
    })
}

#[test]
fn the_front_is_split_from_the_body() {
    let text = "---\nid: p1\ntitle: Ship it\n---\n\n# Plan\nBody.\n";
    assert_eq!(
        split_front(text),
        Some(("id: p1\ntitle: Ship it\n", "# Plan\nBody.\n"))
    );
    assert_eq!(
        split_front("---\r\nid: p1\r\n---\r\nBody"),
        Some(("id: p1\r\n", "Body"))
    );
    assert_eq!(split_front("# No front"), None);
    assert_eq!(split_front("---\nid: p1\nno end"), None);
}

#[test]
fn a_plan_reads_draft_then_active_then_finished() -> TestResult {
    use PhaseStatus::{Done, Pending, Skipped};
    let draft = front(false)?;
    assert_eq!(state(&draft, &[("01", Pending)], &[]), PlanState::Draft);
    let active = front(true)?;
    assert_eq!(state(&active, &[("01", Pending)], &[]), PlanState::Active);
    assert_eq!(
        state(&active, &[("01", Done), ("02", Skipped)], &[]),
        PlanState::Finished
    );
    assert_eq!(state(&active, &[], &[]), PlanState::Active);
    Ok(())
}

#[test]
fn a_pending_decision_keeps_a_plan_open_and_waits_for_the_phase_it_blocks() -> TestResult {
    use PhaseStatus::{Done, Pending};
    let active = front(true)?;
    let open = decision("pending", None)?;
    assert_eq!(state(&active, &[("01", Done)], &[open]), PlanState::Active);
    let blocking = decision("pending", Some("02"))?;
    assert_eq!(
        state(&active, &[("01", Done), ("02", Pending)], &[blocking]),
        PlanState::Waiting
    );
    Ok(())
}

#[test]
fn blocked_comes_before_waiting_and_waiting_before_running() -> TestResult {
    use PhaseStatus::{Blocked, Person, Running, Verifying};
    let mut active = front(true)?;
    assert_eq!(
        state(&active, &[("01", Blocked), ("02", Person)], &[]),
        PlanState::Blocked
    );
    assert_eq!(
        state(&active, &[("01", Running), ("02", Person)], &[]),
        PlanState::Waiting
    );
    assert_eq!(
        state(&active, &[("01", Verifying)], &[]),
        PlanState::Running
    );
    active.pause()?;
    assert_eq!(
        state(&active, &[("01", PhaseStatus::Interrupted)], &[]),
        PlanState::Paused
    );
    active.cancel()?;
    assert_eq!(
        state(&active, &[("01", Running)], &[]),
        PlanState::Cancelled
    );
    Ok(())
}

#[test]
fn an_empty_activation_reads_as_a_draft_and_withholds_running() -> TestResult {
    let mut plan = front(false)?;
    plan.activated = Some(String::new());
    assert!(!plan.is_activated());
    assert_eq!(
        state(&plan, &[("01", PhaseStatus::Pending)], &[]),
        PlanState::Draft
    );
    assert_eq!(plan.pause(), Err(PlanChangeError::Draft));
    assert_eq!(plan.resume(), Err(PlanChangeError::Draft));
    plan.activate("Ed", "2026-12-02T09:00:00Z")?;
    assert!(plan.is_activated());
    Ok(())
}

#[test]
fn the_person_activates_pauses_resumes_and_cancels() -> TestResult {
    let mut plan = front(false)?;
    assert_eq!(plan.pause(), Err(PlanChangeError::Draft));
    plan.activate("Ed", "2026-12-02T09:00:00Z")?;
    assert_eq!(plan.activated_by.as_deref(), Some("Ed"));
    assert_eq!(plan.activate("Ed", "later"), Err(PlanChangeError::Active));
    plan.pause()?;
    assert_eq!(plan.paused, Some(true));
    plan.resume()?;
    assert_eq!(plan.paused, None);
    plan.cancel()?;
    assert_eq!(plan.resume(), Err(PlanChangeError::Cancelled));
    Ok(())
}

#[test]
fn a_phase_front_reads_with_its_runner_part() -> TestResult {
    let phase: PhaseFront = serde_json::from_value(json!({
        "title": "First", "executor": "sonnet", "depends": ["01"],
        "verify": { "kind": "command", "run": "cargo test", "expect": 3 },
        "status": "interrupted", "round": 2,
        "files": [{ "path": "src/lib.rs", "add": 4, "del": 1 }, { "path": "README.md" }]
    }))?;
    assert_eq!(phase.status, Some(PhaseStatus::Interrupted));
    assert_eq!(phase.files.len(), 2);
    let back = serde_json::to_value(&phase)?;
    assert_eq!(back["verify"]["expect"], json!(3));
    assert!(back.get("agent").is_none());
    Ok(())
}
