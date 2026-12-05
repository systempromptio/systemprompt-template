//! The phase proof in process over `FakeFarm`: a routine's run asks a
//! question, the viewer shows it, the reply goes out through the farm's answer
//! call and the run finishes; and a live run is stopped.

use std::sync::Arc;

use chrono::{DateTime, TimeZone, Utc};
use serde_json::{Map, Value};
use systemprompt_device_members::routines::farm::{
    FakeFarm, FarmClient, FarmLaunch, FarmTaskState,
};
use systemprompt_routines::model::RunId;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::scheduled::runs::{RunViewIntent, RunsPanelIntent, ScheduledRunState};
use systemprompt_ui_views::transcript::RowRef;
use tokio::runtime::{Builder, Runtime};

use super::super::scheduled::runs::{RunsDesk, RunsEffect, RunsService};

fn clock() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 2, 9, 0, 0)
        .single()
        .unwrap_or_else(|| panic!("a fixed instant"))
}

fn runtime() -> Runtime {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"))
}

struct Rig {
    farm: Arc<FakeFarm>,
    client: FarmClient,
    service: RunsService,
    desk: RunsDesk,
}

fn rig() -> Rig {
    let farm = Arc::new(FakeFarm::new(clock()));
    let client = FarmClient::new(Arc::<FakeFarm>::clone(&farm));
    let service = RunsService::new(client.clone(), clock());
    Rig {
        farm,
        client,
        service,
        desk: RunsDesk::default(),
    }
}

impl Rig {
    async fn launch(&self) -> RunId {
        let mut context = Map::new();
        context.insert("routineName".to_owned(), Value::from("Morning digest"));
        let launch = FarmLaunch {
            prompt: Some("Summarise the inbox".to_owned()),
            origin_context: Some(context),
            ..FarmLaunch::default()
        };
        self.client
            .launch(&launch)
            .await
            .unwrap_or_else(|e| panic!("{e}"))
            .task_id
    }

    // Why: every effect is carried and its answer applied until none is
    // left but the timer, as the runner would.
    async fn settle(&mut self, mut effects: Vec<RunsEffect>) -> usize {
        let mut wakes = 0;
        while let Some(effect) = effects.first().cloned() {
            effects.remove(0);
            if matches!(effect, RunsEffect::Wake(_)) {
                wakes += 1;
            }
            if let Some(event) = self.service.carry(effect).await {
                effects.extend(self.desk.on_event(event, clock()));
            }
        }
        wakes
    }

    fn state(&self) -> Option<ScheduledRunState> {
        self.desk.view.run.as_ref().map(|run| run.row.state)
    }
}

#[test]
fn a_routine_run_asks_the_viewer_shows_it_the_reply_goes_and_the_run_finishes() {
    runtime().block_on(async {
        let mut rig = rig();
        let id = rig.launch().await;
        let first = rig.desk.start();
        assert_eq!(rig.settle(first).await, 1, "one timer for the next poll");
        assert_eq!(rig.desk.panel.load, PageLoad::Ready);
        assert_eq!(rig.desk.panel.runs.len(), 1);
        assert_eq!(
            rig.desk.panel.runs[0].routine.as_deref(),
            Some("Morning digest")
        );

        let opened = rig.desk.open_run(id.clone());
        rig.settle(opened).await;
        assert_eq!(rig.desk.view.load, PageLoad::Ready);

        rig.farm.advance(&id, FarmTaskState::Running);
        rig.farm.ask(
            &id,
            "Which folder?",
            Some(vec!["Inbox".to_owned(), "All".to_owned()]),
        );
        rig.settle(vec![RunsEffect::Poll]).await;
        assert_eq!(rig.state(), Some(ScheduledRunState::Asking));
        let asked = rig
            .desk
            .view
            .run
            .as_ref()
            .and_then(|run| run.question.clone());
        assert_eq!(
            asked.as_ref().map(|q| q.text.as_str()),
            Some("Which folder?")
        );
        assert!(
            rig.desk.panel.runs[0].unread,
            "a run that asks needs the person"
        );

        rig.desk.reply = TextEdit::new("Inbox only");
        let sent = rig.desk.on_view(RunViewIntent::SendReply);
        assert!(matches!(
            sent.as_slice(),
            [RunsEffect::Answer { seq: 1, .. }]
        ));
        rig.settle(sent).await;
        assert!(rig.farm.calls().contains(&"farm_answer_task"));
        assert_eq!(
            rig.desk.reply.text, "",
            "the field empties once the answer is taken"
        );
        assert_eq!(rig.state(), Some(ScheduledRunState::Running));
        assert!(
            rig.desk
                .view
                .run
                .as_ref()
                .is_some_and(|run| run.question.is_none())
        );

        rig.farm.advance(&id, FarmTaskState::Succeeded);
        rig.settle(vec![RunsEffect::Poll]).await;
        assert_eq!(rig.state(), Some(ScheduledRunState::Done));
        let run = rig
            .desk
            .view
            .run
            .clone()
            .unwrap_or_else(|| panic!("the run is shown"));
        assert!(run.result.is_some(), "a finished run reads its summary");
        assert!(run.can_rerun && !run.can_cancel);
    });
}

#[test]
fn a_choice_answers_the_question_by_its_option() {
    runtime().block_on(async {
        let mut rig = rig();
        let id = rig.launch().await;
        rig.farm.advance(&id, FarmTaskState::Running);
        rig.farm
            .ask(&id, "Go on?", Some(vec!["Yes".to_owned(), "No".to_owned()]));
        let first = rig.desk.start();
        rig.settle(first).await;
        let opened = rig.desk.open_run(id);
        rig.settle(opened).await;
        let sent = rig.desk.on_view(RunViewIntent::Answer(1));
        assert!(matches!(sent.as_slice(), [RunsEffect::Answer { text, .. }] if text == "No"));
    });
}

#[test]
fn stop_cancels_a_live_run() {
    runtime().block_on(async {
        let mut rig = rig();
        let id = rig.launch().await;
        rig.farm.advance(&id, FarmTaskState::Running);
        let first = rig.desk.start();
        rig.settle(first).await;
        let opened = rig.desk.on_panel(
            RunsPanelIntent::Open(RowRef(id.as_str().to_owned())),
            clock(),
        );
        rig.settle(opened).await;
        assert!(rig.desk.view.run.as_ref().is_some_and(|run| run.can_cancel));
        let stop = rig.desk.on_view(RunViewIntent::Cancel);
        assert!(rig.desk.view.busy.is_some(), "Stop shows it is in flight");
        rig.settle(stop).await;
        assert!(rig.desk.view.busy.is_none());
        assert!(rig.farm.calls().contains(&"farm_cancel_task"));
        assert_eq!(rig.state(), Some(ScheduledRunState::Cancelled));
    });
}

#[test]
fn run_again_launches_the_prompt_and_opens_the_new_run() {
    runtime().block_on(async {
        let mut rig = rig();
        let id = rig.launch().await;
        rig.farm.advance(&id, FarmTaskState::Failed);
        let first = rig.desk.start();
        rig.settle(first).await;
        let opened = rig.desk.open_run(id.clone());
        rig.settle(opened).await;
        let again = rig.desk.on_view(RunViewIntent::Rerun);
        rig.settle(again).await;
        assert!(rig.desk.open.as_ref().is_some_and(|open| open != &id));
        assert_eq!(rig.desk.tasks.len(), 2);
    });
}

#[test]
fn a_refused_stop_keeps_the_run_and_says_why() {
    runtime().block_on(async {
        let mut rig = rig();
        let id = rig.launch().await;
        rig.farm.advance(&id, FarmTaskState::Succeeded);
        let first = rig.desk.start();
        rig.settle(first).await;
        let opened = rig.desk.open_run(id.clone());
        rig.settle(opened).await;
        rig.settle(vec![RunsEffect::Cancel(id)]).await;
        assert!(rig.desk.view.fault.is_some());
        assert_eq!(rig.state(), Some(ScheduledRunState::Done));
    });
}
