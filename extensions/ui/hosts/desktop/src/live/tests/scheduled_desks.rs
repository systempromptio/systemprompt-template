//! Scheduled's runs, run and plans pages joined to the window: the list
//! leads to the runs panel and to the plans, a routine gone from the store
//! shows no runs, polling starts once, a run opens in the viewer and Back
//! returns to the panel; every page and the list draw.

use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::runs::{RunViewIntent, RunsScope};
use systemprompt_ui_views::transcript::RowRef;

use super::super::scheduled::desks::{self, DesksEffect};
use super::super::scheduled::runs::RunsEffect;
use super::super::scheduled::{ID, ScheduledPage, intent};
use super::super::{Effect, LiveApp, intents, view};
use super::signed_in;

fn opened() -> LiveApp {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    app
}

fn runs_effects(app: &mut LiveApp) -> Vec<RunsEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::Desks(DesksEffect::Runs(effect)) => Some(effect),
            _ => None,
        })
        .collect()
}

fn draws(app: LiveApp, key: &str) {
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], (1200.0, 800.0));
    rt.frame(1.0 / 60.0);
    assert!(
        rt.elements()
            .into_iter()
            .any(|e| e.key.as_deref() == Some(key)),
        "{key} is drawn"
    );
}

#[test]
fn the_runs_panel_opens_from_the_list_and_starts_polling_once() {
    let mut app = opened();
    desks::show_runs(&mut app, None);
    assert_eq!(app.scheduled.page, ScheduledPage::Runs);
    assert!(matches!(
        runs_effects(&mut app).as_slice(),
        [RunsEffect::Poll]
    ));
    desks::show_runs(&mut app, None);
    assert_eq!(runs_effects(&mut app).len(), 0);
    draws(app, "scheduled-runs-page");
}

#[test]
fn a_routine_no_longer_stored_shows_no_runs() {
    let mut app = opened();
    intent(
        &mut app,
        ScheduledIntent::AllRuns(RowRef("rtn_gone".to_owned())),
    );
    assert_eq!(app.scheduled.page, ScheduledPage::Runs);
    assert_eq!(app.desks.runs.panel.scope, RunsScope::Routine);
    assert!(
        app.desks
            .runs
            .routine
            .as_ref()
            .is_some_and(|routine| !routine.kept)
    );
    assert_eq!(app.desks.runs.panel.runs, Vec::new());
}

#[test]
fn a_run_opens_in_the_viewer_and_back_returns_to_the_panel() {
    let mut app = opened();
    intent(
        &mut app,
        ScheduledIntent::OpenRun(RowRef("run_1".to_owned())),
    );
    assert_eq!(app.scheduled.page, ScheduledPage::Run);
    let effects = runs_effects(&mut app);
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, RunsEffect::Read(id) if id.as_str() == "run_1"))
    );
    desks::run_view(&mut app, RunViewIntent::Back);
    assert_eq!(app.scheduled.page, ScheduledPage::Runs);
    draws(app, "scheduled-runs-page");
}

#[test]
fn the_plans_page_draws_with_no_project() {
    let mut app = opened();
    desks::show_plans(&mut app);
    assert_eq!(app.scheduled.page, ScheduledPage::Plans);
    draws(app, "scheduled-plans-page");
}

// Create with chat, the chat proposals' cards and a routine shown from
// elsewhere: the chat opens with the setup prompt, a background card shows
// the setting as before and after, a Cloud proposal waits on Cloud and gives
// up with a reason, the events lookup is answered at once, a command, check
// and retry read as the card says, and a routine opens on its detail.

mod chat_proposals {
    use systemprompt_routines::model::{ChatRequest, RoutineId};
    use systemprompt_routines::proposals::{DeskEvent, ProposalDesk};
    use systemprompt_routines::settings::TaskSettings;
    use systemprompt_ui_views::components::locale::Locale;
    use systemprompt_ui_views::scheduled::ScheduledIntent;
    use systemprompt_ui_views::scheduled::proposals::{
        ProposalField, ProposalStage, ProposalValue, ProposalWarning, RoutineProposalIntent,
        setup_prompt,
    };
    use systemprompt_ui_views::transcript::RowRef;

    use super::super::super::scheduled::runs::proposals::{ProposalCards, ProposalOutcome};
    use super::super::super::scheduled::{ID, ScheduledPage, desks, intent};
    use super::super::super::{Effect, Page};
    use super::{draws, opened};

    fn request(raw: serde_json::Value) -> ChatRequest {
        serde_json::from_value(raw).unwrap_or_else(|e| panic!("{e}"))
    }

    fn propose(id: &str, extra: serde_json::Value) -> ChatRequest {
        let mut proposal = serde_json::json!({
            "name": "Nightly check",
            "repeat": "daily",
            "time": "02:00",
            "instructions": "Check the build"
        });
        if let (Some(map), serde_json::Value::Object(more)) = (proposal.as_object_mut(), extra) {
            map.extend(more);
        }
        request(serde_json::json!({
            "id": id, "session": "chat-1", "kind": "propose", "proposal": proposal
        }))
    }

    fn heard(cards: &mut ProposalCards, request: ChatRequest) {
        cards.heard(DeskEvent::Request(Box::new(request)));
    }

    fn fresh() -> RoutineId {
        RoutineId::try_new("routine-1").unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn create_with_chat_starts_a_chat_with_the_setup_prompt() {
        let mut app = opened();
        intent(&mut app, ScheduledIntent::CreateWithChat);
        assert_eq!(app.page, Page::Session);
        let prompt = setup_prompt(app.locale);
        let effects = app.take_effects();
        let started = effects.iter().any(|e| match e {
            Effect::Start { outgoing, .. } => outgoing.submission.text == prompt,
            _ => false,
        });
        let waits = effects.iter().any(|e| matches!(e, Effect::ChooseProject))
            && app.composer.draft.text == prompt;
        assert!(
            started || waits,
            "the setup prompt is sent or waits on a folder"
        );
    }

    #[test]
    fn create_with_chat_never_reaches_the_section_as_a_withheld_notice() {
        let mut app = opened();
        intent(&mut app, ScheduledIntent::CreateWithChat);
        assert!(app.scheduled.notice.is_none());
    }

    #[test]
    fn the_background_card_shows_the_setting_before_and_after_and_keeps_it() {
        let desk = ProposalDesk::new();
        let mut cards = ProposalCards::default();
        heard(
            &mut cards,
            request(serde_json::json!({
                "id": "req-bg", "session": "chat-1", "kind": "settings",
                "settings": { "background": true, "before": false }
            })),
        );
        let card = cards.waiting().cloned().unwrap_or_else(|| panic!("a card"));
        let row = card
            .changes
            .iter()
            .find(|c| c.field == ProposalField::Background)
            .unwrap_or_else(|| panic!("the background row"));
        assert_eq!(row.value, ProposalValue::Switch(true));
        assert_eq!(row.before, Some(ProposalValue::Switch(false)));
        let out = cards.on_intent(&desk, RoutineProposalIntent::Accept(card.id), (fresh(), 0));
        assert_eq!(
            out,
            Some(ProposalOutcome::Settings(TaskSettings { background: true }))
        );
    }

    #[test]
    fn a_cloud_proposal_waits_on_cloud_then_gives_up_with_a_reason() {
        let desk = ProposalDesk::new();
        let mut cards = ProposalCards::default();
        heard(
            &mut cards,
            propose("req-cloud", serde_json::json!({ "where": "farm" })),
        );
        assert!(cards.cloud_waiting());
        let id = RowRef("req-cloud".to_owned());
        let out = cards.on_intent(&desk, RoutineProposalIntent::Accept(id), (fresh(), 0));
        assert_eq!(out, None, "Schedule waits for Cloud");
        cards.cloud_gone(&desk);
        assert_eq!(cards.cards[0].stage, ProposalStage::CloudUnavailable);
        assert!(cards.waiting().is_none());
        assert!(!cards.cloud_waiting());
    }

    #[test]
    fn a_cloud_proposal_is_decided_once_cloud_answers() {
        let mut cards = ProposalCards::default();
        heard(
            &mut cards,
            propose("req-cloud", serde_json::json!({ "where": "farm" })),
        );
        cards.cloud_ready();
        assert_eq!(cards.cards[0].stage, ProposalStage::Asking);
    }

    #[test]
    fn the_events_lookup_is_answered_at_once_and_an_event_reads_as_withheld() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap_or_else(|e| panic!("{e}"));
        runtime.block_on(async {
            let desk = ProposalDesk::new();
            let mut events = desk.subscribe();
            let asking = desk.clone();
            let lookup = request(serde_json::json!({
                "id": "req-ev", "session": "chat-1", "kind": "events"
            }));
            let answer = tokio::spawn(async move { asking.ask(lookup).await.ok() });
            let Ok(event) = events.recv().await else {
                panic!("the desk tells the window");
            };
            assert!(ProposalCards::answer_lookup(&desk, &event, Locale::En));
            let said = answer
                .await
                .ok()
                .flatten()
                .unwrap_or_else(|| panic!("answered"));
            assert!(!said.error);
            assert!(said.text.contains("event task"), "{}", said.text);
        });
        let mut cards = ProposalCards::default();
        heard(
            &mut cards,
            propose(
                "req-follow",
                serde_json::json!({ "event": { "server": "mail", "event": "received" } }),
            ),
        );
        let row = cards.cards[0]
            .changes
            .iter()
            .find(|c| c.field == ProposalField::Event)
            .map(|c| c.value.clone());
        assert_eq!(
            row,
            Some(ProposalValue::Withheld("mail: received".to_owned()))
        );
    }

    #[test]
    fn a_command_check_and_retry_read_as_the_card_says() {
        let mut cards = ProposalCards::default();
        heard(
            &mut cards,
            propose(
                "req-cmd",
                serde_json::json!({
                    "command": "make test",
                    "check": "test -f done",
                    "retry": { "attempts": 2, "minutes": 5 }
                }),
            ),
        );
        let card = &cards.cards[0];
        let value = |field| {
            card.changes
                .iter()
                .find(|c| c.field == field)
                .map(|c| c.value.clone())
        };
        assert_eq!(
            value(ProposalField::Command),
            Some(ProposalValue::Withheld("make test".to_owned()))
        );
        assert_eq!(
            value(ProposalField::Check),
            Some(ProposalValue::Withheld("test -f done".to_owned()))
        );
        assert_eq!(
            value(ProposalField::Retry),
            Some(ProposalValue::Retry {
                attempts: 2,
                minutes: 5
            })
        );
        assert!(card.warnings.contains(&ProposalWarning::Command));
    }

    #[test]
    fn a_waiting_cloud_card_draws_over_the_list() {
        let mut app = opened();
        heard(
            &mut app.desks.cards,
            propose("req-cloud", serde_json::json!({ "where": "farm" })),
        );
        draws(app, "routine-proposal-cloud-waiting");
    }

    #[test]
    fn a_routine_shown_from_elsewhere_opens_on_its_detail() {
        let mut app = opened();
        app.page = Page::Session;
        let at = RowRef("rtn_morning".to_owned());
        desks::focus_routine(&mut app, at.clone());
        assert_eq!(app.page, Page::Destination(ID.to_owned()));
        assert_eq!(app.scheduled.page, ScheduledPage::Detail(at));
    }

    #[test]
    fn edit_on_a_run_opens_the_routine_it_names() {
        let mut app = opened();
        app.page = Page::Session;
        let task: systemprompt_device_members::routines::farm::FarmTask =
            serde_json::from_value(serde_json::json!({
                "task_id": "run-edit",
                "state": "succeeded",
                "origin_context": { "routineId": "rtn_morning" },
            }))
            .unwrap_or_else(|e| panic!("{e}"));
        let id = task.task_id.clone();
        app.desks.runs.tasks.insert(id.clone(), task);
        app.desks.runs.open = Some(id);
        desks::run_view(
            &mut app,
            systemprompt_ui_views::scheduled::runs::RunViewIntent::Edit,
        );
        assert_eq!(app.page, Page::Destination(ID.to_owned()));
        assert_eq!(
            app.scheduled.page,
            ScheduledPage::Detail(RowRef("rtn_morning".to_owned()))
        );
    }
}
