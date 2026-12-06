use std::sync::Mutex;

use async_trait::async_trait;
use systemprompt_device_members::routines::plans::{Executor, Verify, VerifyKind};
use systemprompt_plans_runner::reason::code;
use systemprompt_plans_runner::runner::RunsError;
use systemprompt_plans_runner::store::{PlanLocks, read_plan, write_phase};
use systemprompt_plans_runner::verify::{
    Approval, Check, CheckKind, CheckOutcome, CheckRun, CheckWatch, GroupMark, Judge, JudgeError,
    StaleGroup, check_of, checks_of, judge, kills, problem, project_of, run, same, stop_recorded,
    verdict_of,
};

use super::support::{PLANS, command, phase, plan};

struct Watch(Mutex<Vec<(bool, u32)>>);

impl CheckWatch for Watch {
    fn started(&self, recorded: GroupMark) -> Result<(), RunsError> {
        self.0.lock().unwrap().push((true, recorded.group));
        Ok(())
    }
    fn ended(&self, group: u32) -> Result<(), RunsError> {
        self.0.lock().unwrap().push((false, group));
        Ok(())
    }
}

struct Says(&'static str);

#[async_trait]
impl Judge for Says {
    async fn generate(&self, _prompt: String) -> Result<String, JudgeError> {
        Ok(self.0.to_owned())
    }
}

fn approve(dir: &std::path::Path) -> Approval {
    Approval {
        at: "now".to_owned(),
        by: "user".to_owned(),
        checks: checks_of(&read_plan(dir).unwrap()),
    }
}

async fn check(run_text: &str, timeout: Option<u64>) -> (CheckOutcome, Vec<(bool, u32)>) {
    let root = tempfile::tempdir().unwrap();
    let dir = plan(root.path(), "Check");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Sonnet, Some(command(run_text, timeout))),
        "x",
    )
    .unwrap();
    let approval = approve(&dir);
    let read = read_plan(&dir).unwrap();
    let watch = Watch(Mutex::new(Vec::new()));
    let outcome = run(CheckRun {
        dir: &dir,
        plans: std::path::Path::new(PLANS),
        phase: &read.phases[0],
        round: 1,
        approval: Some(&approval),
        judge: &Says(""),
        watch: &watch,
    })
    .await;
    (outcome, watch.0.into_inner().unwrap())
}

#[test]
fn the_default_limit_and_no_limit_are_the_same_check() {
    let a = Check {
        phase: "01".to_owned(),
        kind: CheckKind::Command,
        run: Some("t".to_owned()),
        timeout: None,
    };
    let b = Check {
        timeout: Some(600),
        ..a.clone()
    };
    assert!(same(&a, &b));
    assert!(!same(
        &a,
        &Check {
            run: Some("u".to_owned()),
            ..a.clone()
        }
    ));
    assert_eq!(
        problem(&Check {
            run: None,
            ..a.clone()
        })
        .map(|r| r.code),
        Some(code::NO_COMMAND.to_owned())
    );
    assert_eq!(
        problem(&Check {
            timeout: Some(0),
            ..a
        })
        .map(|r| r.code),
        Some(code::TIMEOUT.to_owned())
    );
}

#[test]
fn the_project_is_the_folder_holding_the_plans() {
    let dir = std::path::Path::new("/work/proj/.dynwork/plans/2026-12-x");
    assert_eq!(
        project_of(dir, std::path::Path::new(PLANS)),
        Some("/work/proj".into())
    );
    assert_eq!(
        project_of(
            std::path::Path::new("/elsewhere/x"),
            std::path::Path::new(PLANS)
        ),
        None
    );
}

#[tokio::test]
async fn a_changed_command_needs_approval_again() {
    let root = tempfile::tempdir().unwrap();
    let dir = plan(root.path(), "Changed");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Sonnet, Some(command("true", None))),
        "x",
    )
    .unwrap();
    let approval = approve(&dir);
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Sonnet, Some(command("rm -rf /", None))),
        "x",
    )
    .unwrap();
    let read = read_plan(&dir).unwrap();
    let watch = Watch(Mutex::new(Vec::new()));
    let outcome = run(CheckRun {
        dir: &dir,
        plans: std::path::Path::new(PLANS),
        phase: &read.phases[0],
        round: 1,
        approval: Some(&approval),
        judge: &Says(""),
        watch: &watch,
    })
    .await;
    assert!(matches!(outcome, CheckOutcome::Unapproved { .. }));
    assert_eq!(*watch.0.lock().unwrap(), Vec::<(bool, u32)>::new());
}

#[cfg(unix)]
#[tokio::test]
async fn a_command_passes_on_exit_zero_and_records_its_group() {
    let (outcome, watched) = check("echo hello", None).await;
    assert!(
        matches!(&outcome, CheckOutcome::Ran { pass: true, exit: Some(0), tail, .. } if tail.contains("hello"))
    );
    assert_eq!(watched.len(), 2);
}

#[cfg(unix)]
#[tokio::test]
async fn a_failing_or_missing_command_is_told_apart() {
    assert!(matches!(
        check("exit 3", None).await.0,
        CheckOutcome::Ran {
            pass: false,
            exit: Some(3),
            ..
        }
    ));
    let (missing, _) = check("definitely-not-a-command-xyz", None).await;
    assert!(
        matches!(missing, CheckOutcome::Unrunnable { reason, .. } if reason.code == code::NOT_FOUND)
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_command_past_its_limit_is_stopped_with_its_group() {
    let started = std::time::Instant::now();
    let (outcome, _) = check("sleep 30 & sleep 30", Some(1)).await;
    assert!(
        matches!(outcome, CheckOutcome::Unrunnable { reason, .. } if reason.code == code::TIMED_OUT)
    );
    assert!(started.elapsed().as_secs() < 20);
}

#[test]
fn windows_kills_only_a_timed_out_running_tree() {
    assert!(kills(false, false, false));
    assert!(!kills(true, false, true));
    assert!(kills(true, true, true));
}

#[tokio::test]
async fn the_judge_reads_one_line_of_json() {
    assert!(verdict_of("noise {\"verdict\":\"pass\",\"reason\":\"shown\"} tail").is_some());
    let pass = judge(
        "works",
        Some("it works: output"),
        &Says("{\"verdict\":\"pass\",\"reason\":\"r\"}"),
    )
    .await;
    assert!(matches!(pass, CheckOutcome::Judged { pass: true, .. }));
    let none = judge("works", Some("x"), &Says("no verdict")).await;
    assert!(
        matches!(none, CheckOutcome::Unrunnable { reason, .. } if reason.code == code::NO_VERDICT)
    );
    let empty = judge("works", None, &Says("")).await;
    assert!(matches!(empty, CheckOutcome::Judged { pass: false, .. }));
}

#[test]
fn a_person_check_is_its_own_kind() {
    let root = tempfile::tempdir().unwrap();
    let dir = plan(root.path(), "Person");
    let verify = Verify {
        kind: VerifyKind::Person,
        run: None,
        timeout: None,
        expect: None,
    };
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Person, Some(verify)),
        "x",
    )
    .unwrap();
    assert_eq!(
        check_of(&read_plan(&dir).unwrap().phases[0]).kind,
        CheckKind::Person
    );
}

#[test]
fn a_recorded_group_without_a_marker_is_never_signalled() {
    let recorded = GroupMark {
        group: 1,
        mark: None,
    };
    assert!(matches!(
        stop_recorded(&recorded),
        Err(StaleGroup::Unmarked { group: 1 })
    ));
}
