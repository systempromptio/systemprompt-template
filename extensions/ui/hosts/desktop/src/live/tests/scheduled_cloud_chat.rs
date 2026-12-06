//! A finished Cloud run opened as its chat over core's `FakeChats`: Open
//! chat on the run viewer opens the run's thread and replays its transcript
//! with the progress notes as quiet lines, a follow-up reaches the prompt
//! call and its reply streams in once, Withdraw settles the waiting turn,
//! and with no instance applied the chat waits and then says why.

use std::sync::Arc;

use chrono::{DateTime, TimeZone, Utc};
use serde_json::json;
use systemprompt_device_members::routines::chats::{
    ChatLogEvent, ChatMessageId, ChatModels, ChatPromptRequest, ChatThreadId, ChatsApi, ChatsError,
    ThreadPatch,
};
use super::fake_chats::FakeChats;
use systemprompt_device_members::routines::farm::{FakeFarm, FarmClient, FarmLaunch};
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::scheduled::cloud_chat::{
    CloudChatIntent, CloudChatLineKind, CloudChatPhase, CloudUnavailable,
};
use systemprompt_ui_views::scheduled::runs::RunViewIntent;
use tokio::runtime::Builder;

use super::super::scheduled::cloud_chat::{
    self, BUDGET, ChatEffect, ChatEvent, CloudChatDesk, Lookup, TRIES, carry, is_running,
    route_missing,
};
use super::super::scheduled::desks::{self, DesksEffect};
use super::super::scheduled::runs::{RunsEffect, RunsService};
use super::super::scheduled::{ID, ScheduledPage};
use super::super::{Effect, intents, view};
use super::signed_in;

const THREAD: &str = "ses_cloud_run";

fn clock() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 5, 9, 0, 0)
        .single()
        .unwrap_or_else(|| panic!("a fixed instant"))
}

fn block<T>(work: impl Future<Output = T>) -> T {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"))
        .block_on(work)
}

async fn chats() -> FakeChats {
    let models: ChatModels = serde_json::from_value(json!({ "models": [], "default": null }))
        .unwrap_or_else(|e| panic!("{e}"));
    let chats = FakeChats::new(clock(), models);
    let id = ChatThreadId::new(THREAD);
    chats
        .create_thread(&id, &ThreadPatch::default())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    chats.set_reply("**Reading repository**\n\nThree issues triaged.");
    let first = ChatPromptRequest::text(ChatMessageId::new("msg_first"), "Triage the issues");
    chats
        .prompt(&id, &first)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    chats
}

async fn settle(api: &dyn ChatsApi, desk: &mut CloudChatDesk, mut effects: Vec<ChatEffect>) {
    while let Some(effect) = effects.first().cloned() {
        effects.remove(0);
        if let Some(event) = carry(api, effect).await {
            effects.extend(desk.on_event(event));
        }
    }
}

fn kinds(desk: &CloudChatDesk) -> Vec<CloudChatLineKind> {
    desk.model.lines.iter().map(|line| line.kind).collect()
}

#[test]
fn open_chat_replays_the_transcript_with_notes_as_quiet_lines() {
    block(async {
        let api = chats().await;
        let mut desk = CloudChatDesk::default();
        let out = desk.open(ChatThreadId::new(THREAD));
        settle(&api, &mut desk, out).await;
        assert_eq!(desk.model.phase, CloudChatPhase::Ready);
        assert_eq!(
            kinds(&desk),
            vec![
                CloudChatLineKind::Person,
                CloudChatLineKind::Note,
                CloudChatLineKind::Reply
            ]
        );
        assert_eq!(desk.model.lines[1].text, "Reading repository");
    });
}

#[test]
fn a_follow_up_reaches_the_prompt_and_its_reply_is_added_once() {
    block(async {
        let api = chats().await;
        let mut desk = CloudChatDesk::default();
        let out = desk.open(ChatThreadId::new(THREAD));
        settle(&api, &mut desk, out).await;
        desk.draft = TextEdit::new("Now open a pull request");
        let out = desk.on_intent(CloudChatIntent::Send);
        assert!(matches!(out.as_slice(), [ChatEffect::Prompt(_, _)]));
        settle(&api, &mut desk, out).await;
        let page = api
            .messages(&ChatThreadId::new(THREAD), None, None)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            page.messages.len(),
            4,
            "the follow-up and its reply are kept"
        );
        assert_eq!(desk.model.lines.len(), 6);
        assert_eq!(desk.model.phase, CloudChatPhase::Ready);
        let again = vec![ChatEffect::Follow(ChatThreadId::new(THREAD), 0)];
        settle(&api, &mut desk, again).await;
        assert_eq!(
            desk.model.lines.len(),
            6,
            "a replayed log adds no line twice"
        );
    });
}

#[test]
fn withdraw_settles_the_turn_that_waits() {
    block(async {
        let api = chats().await;
        let mut desk = CloudChatDesk::default();
        let out = desk.open(ChatThreadId::new(THREAD));
        settle(&api, &mut desk, out).await;
        desk.draft = TextEdit::new("Wait for me");
        drop(desk.on_intent(CloudChatIntent::Send));
        assert_eq!(desk.model.phase, CloudChatPhase::Replying);
        let out = desk.on_intent(CloudChatIntent::Withdraw);
        assert!(matches!(out.as_slice(), [ChatEffect::Interrupt(_)]));
        settle(&api, &mut desk, out).await;
        assert_eq!(desk.model.phase, CloudChatPhase::Ready);
        assert_eq!(kinds(&desk).last(), Some(&CloudChatLineKind::Withdrawn));
    });
}

#[test]
fn with_no_instance_the_chat_waits_then_says_cloud_is_not_available() {
    let mut desk = CloudChatDesk::default();
    drop(desk.open(ChatThreadId::new(THREAD)));
    for attempt in 1..=TRIES {
        assert!(matches!(
            desk.on_event(ChatEvent::Unready).as_slice(),
            [ChatEffect::Wake(_)]
        ));
        assert_eq!(
            desk.model.phase,
            CloudChatPhase::Waiting {
                attempt: u8::try_from(attempt).unwrap_or(u8::MAX)
            }
        );
        assert!(matches!(
            desk.on_event(ChatEvent::Due).as_slice(),
            [ChatEffect::Load(_)]
        ));
    }
    assert!(desk.on_event(ChatEvent::Unready).is_empty());
    assert_eq!(
        desk.model.phase,
        CloudChatPhase::Unavailable(CloudUnavailable::Withheld)
    );
    assert!(matches!(
        desk.on_intent(CloudChatIntent::Retry).as_slice(),
        [ChatEffect::Load(_)]
    ));
}

#[test]
fn the_run_viewer_open_chat_reaches_the_chat_page_in_the_window() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    let farm = Arc::new(FakeFarm::new(clock()));
    let client = FarmClient::new(Arc::<FakeFarm>::clone(&farm));
    let service = RunsService::new(client.clone(), clock());
    let id = block(async {
        let launch = FarmLaunch {
            prompt: Some("Triage the issues".to_owned()),
            ..FarmLaunch::default()
        };
        let id = client
            .launch(&launch)
            .await
            .unwrap_or_else(|e| panic!("{e}"))
            .task_id;
        app.desks.runs.open = Some(id.clone());
        if let Some(event) = service.carry(RunsEffect::Read(id.clone())).await {
            drop(app.desks.runs.on_event(event, clock()));
        }
        id
    });
    app.desks.runs.open = Some(id.clone());
    if let Some(task) = app.desks.runs.tasks.get_mut(&id) {
        task.session_ref = Some(THREAD.to_owned());
    }
    app.scheduled.page = ScheduledPage::Run;
    app.take_effects();
    desks::run_view(&mut app, RunViewIntent::OpenChat);
    let opened = app.take_effects().into_iter().any(|effect| {
        matches!(effect, Effect::Desks(DesksEffect::Runs(RunsEffect::OpenChat(ref chat))) if chat == THREAD)
    });
    assert!(opened, "Open chat names the run's thread");
    cloud_chat::on_event(&mut app, ChatEvent::Open(ChatThreadId::new(THREAD)));
    assert!(cloud_chat::is_open(&app));
    assert!(app.take_effects().into_iter().any(|effect| {
        matches!(
            effect,
            Effect::Desks(DesksEffect::Chat(ChatEffect::Load(_)))
        )
    }));
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], (1200.0, 800.0));
    rt.frame(1.0 / 60.0);
    assert!(
        rt.elements()
            .into_iter()
            .any(|e| e.key.as_deref() == Some("cloud-chat")),
        "the chat page is drawn over the run"
    );
}

#[test]
fn lookups_answer_within_budget_or_withheld() {
    block(async {
        let api = chats().await;
        let started = std::time::Instant::now();
        let Lookup::Found(rows) = cloud_chat::list(&api, BUDGET).await else {
            panic!("the list answers");
        };
        assert!(rows.iter().any(|row| row.id.as_str() == THREAD));
        assert!(matches!(
            cloud_chat::running(&api, BUDGET, rows).await,
            Lookup::Found(_)
        ));
        let Lookup::Found(messages) =
            cloud_chat::get(&api, BUDGET, &ChatThreadId::new(THREAD)).await
        else {
            panic!("the transcript answers");
        };
        assert_eq!(messages.len(), 2);
        assert!(
            started.elapsed() < BUDGET,
            "every lookup is inside its budget"
        );
    });
}

#[test]
fn a_missing_route_answers_withheld_not_timeout() {
    let missing = ChatsError::Refused {
        status: 404,
        key: String::new(),
    };
    assert!(route_missing(&missing));
    assert!(!route_missing(&ChatsError::NotFound));
    let mut desk = CloudChatDesk::default();
    drop(desk.open(ChatThreadId::new(THREAD)));
    let out = desk.on_event(ChatEvent::Loaded(Err(Arc::new(missing))));
    assert!(
        out.is_empty(),
        "no wait is armed for a route that is not there"
    );
    assert_eq!(
        desk.model.phase,
        CloudChatPhase::Unavailable(CloudUnavailable::Withheld)
    );
    assert!(desk.on_event(ChatEvent::Late).is_empty());
    assert_eq!(
        desk.model.phase,
        CloudChatPhase::Unavailable(CloudUnavailable::Unreachable)
    );
    assert!(matches!(
        desk.on_intent(CloudChatIntent::Retry).as_slice(),
        [ChatEffect::Load(_)]
    ));
}

fn event(seq: i64, kind: &str) -> ChatLogEvent {
    serde_json::from_value(json!({
        "id": format!("evt_{seq}"), "created": seq, "type": kind,
        "data": { "assistantMessageID": "msg_reply" },
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn running_list_marks_running_rows() {
    let going = [event(1, "session.execution.started")];
    let ended = [
        event(1, "session.execution.started"),
        event(2, "session.execution.succeeded"),
    ];
    assert!(is_running(&going));
    assert!(!is_running(&ended));
    assert!(!is_running(&[]));
    block(async {
        let api = chats().await;
        let Lookup::Found(rows) = cloud_chat::list(&api, BUDGET).await else {
            panic!("the list answers");
        };
        let Lookup::Found(rows) = cloud_chat::running(&api, BUDGET, rows).await else {
            panic!("the running lookup answers");
        };
        let row = rows.iter().find(|row| row.id.as_str() == THREAD);
        assert_eq!(
            row.map(|row| row.running),
            Some(false),
            "a finished reply is not running"
        );
    });
}
