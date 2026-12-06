//! What an accepted routine proposal carries out: every field of a proposal
//! lands in the routine, a run proposal starts its routine, a settings
//! proposal keeps the task settings, and Open credentials opens the pane.

use systemprompt_routines::model::{ChatAnswer, ChatRequest, RoutineId, RoutineInstructions};
use systemprompt_routines::proposals::ProposalDesk;
use systemprompt_routines::settings::TaskSettings;
use systemprompt_routines::store::LocalEdit;
use systemprompt_ui_views::scheduled::proposals::RoutineProposalIntent;
use systemprompt_ui_views::transcript::RowRef;
use tokio::runtime::Builder;
use tokio::task::JoinHandle;

use super::super::scheduled::runs::proposals::{ProposalCards, ProposalOutcome};

fn fresh() -> RoutineId {
    RoutineId::try_new("routine-1").unwrap_or_else(|e| panic!("{e}"))
}

fn asked(desk: &ProposalDesk, raw: serde_json::Value) -> JoinHandle<Option<ChatAnswer>> {
    let desk = desk.clone();
    let request: ChatRequest = serde_json::from_value(raw).unwrap_or_else(|e| panic!("{e}"));
    tokio::spawn(async move { desk.ask(request).await.ok() })
}

fn run<F: Future<Output = ()>>(test: F) {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"))
        .block_on(test);
}

async fn accepted(raw: serde_json::Value) -> Option<ProposalOutcome> {
    let desk = ProposalDesk::new();
    let id = raw["id"].as_str().unwrap_or_default().to_owned();
    let answer = asked(&desk, raw);
    let mut cards = ProposalCards::default();
    while desk.pending().requests.is_empty() {
        tokio::task::yield_now().await;
    }
    cards.seed(&desk);
    // Why: Cloud is reachable here, so a Cloud proposal can be decided.
    cards.cloud_ready();
    let accept = RoutineProposalIntent::Accept(RowRef(id));
    let outcome = cards.on_intent(&desk, accept, (fresh(), 0));
    assert!(answer.await.ok().flatten().is_some_and(|said| !said.error));
    outcome
}

#[test]
fn every_field_a_proposal_carries_lands_in_the_routine() {
    run(async {
        let outcome = accepted(serde_json::json!({
            "id": "req-full", "session": "chat-1", "kind": "propose",
            "proposal": {
                "name": "Weekly report", "repeat": "weekly", "time": "07:15", "days": [1, 3],
                "timezone": "Europe/Madrid", "instructions": "Write it.", "check": "test -f go",
                "retry": { "attempts": 3, "minutes": 10 }, "where": "farm",
                "permissions": "bypass", "folder": "/work", "repository": "https://git/app.git",
                "branch": "main", "repositoryCredential": "git-token", "notify": "every",
                "secrets": [{ "variable": "API_KEY", "credential": "api" }]
            }
        }))
        .await;
        let Some(ProposalOutcome::Edit(edit)) = outcome else {
            panic!("a proposal creates a routine");
        };
        let LocalEdit::Create { definition, .. } = *edit else {
            panic!("a proposal creates a routine");
        };
        let schedule = definition.schedule.unwrap_or_else(|| panic!("a schedule"));
        assert_eq!(schedule.cron, "15 07 * * 1,3");
        assert_eq!(schedule.timezone, "Europe/Madrid");
        assert!(matches!(
            &definition.instructions,
            RoutineInstructions::Prompt { text } if text == "Write it."
        ));
        assert_eq!(
            definition.check.map(|c| c.command).as_deref(),
            Some("test -f go")
        );
        assert_eq!(
            definition.retry.map(|r| (r.attempts, r.minutes)),
            Some((3, 10))
        );
        let option = |key: &str| definition.options.get(key).cloned();
        assert_eq!(option("location"), Some(serde_json::json!("cloud")));
        assert_eq!(option("permissions"), Some(serde_json::json!("bypass")));
        assert_eq!(option("folder"), Some(serde_json::json!("/work")));
        assert_eq!(option("branch"), Some(serde_json::json!("main")));
        assert_eq!(option("access"), Some(serde_json::json!("git-token")));
        assert_eq!(option("notify"), Some(serde_json::json!("every")));
        assert_eq!(
            option("envCredentials"),
            Some(serde_json::json!({ "API_KEY": "api" }))
        );
    });
}

#[test]
fn a_run_proposal_starts_its_routine() {
    run(async {
        let outcome = accepted(serde_json::json!({
            "id": "req-run", "session": "chat-1", "kind": "run", "routine": "rtn_morning"
        }))
        .await;
        let routine = RoutineId::try_new("rtn_morning").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(outcome, Some(ProposalOutcome::Run(routine)));
    });
}

#[test]
fn a_settings_proposal_keeps_the_task_settings() {
    run(async {
        let outcome = accepted(serde_json::json!({
            "id": "req-settings", "session": "chat-1", "kind": "settings",
            "settings": { "background": true, "before": false }
        }))
        .await;
        assert_eq!(
            outcome,
            Some(ProposalOutcome::Settings(TaskSettings { background: true }))
        );
    });
}

#[test]
fn open_credentials_asks_for_the_credentials_pane() {
    let desk = ProposalDesk::new();
    let mut cards = ProposalCards::default();
    let intent = RoutineProposalIntent::OpenCredentials(RowRef("req-x".to_owned()));
    assert_eq!(
        cards.on_intent(&desk, intent, (fresh(), 0)),
        Some(ProposalOutcome::Credentials)
    );
}
