// The run viewer and the runs panel in every read state at every size,
// brand and scheme; a run's question answered by a press, the reply sent
// once written, Stop on a live run and Run again on a finished one; the
// panel filtered by state with its live count, Open on a row, and the
// words in each language; every intent reachable from the palette.

use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_models::session::time::Ago;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{PageLoad, PolicyRefusal, PolicySource};
use systemprompt_ui_views::scheduled::runs::{
    RUN_VIEW_KEY, RUNS_PANEL_KEY, RunConversation, RunFacts, RunQuestion, RunTrigger, RunViewHost,
    RunViewIntent, RunViewModel, RunsFilter, RunsPanelIntent, RunsPanelModel, ScheduledRunRow,
    ScheduledRunState, run_view_bindings_in, run_viewer, runs_panel, runs_panel_bindings_in,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{
    BRAND, REGULAR, assert_labelled, assert_still, find, has, matrix, run, sizes, tokens,
};

fn loads() -> Vec<PageLoad> {
    vec![
        PageLoad::Loading,
        PageLoad::Ready,
        PageLoad::Offline,
        PageLoad::Empty,
        PageLoad::Stale {
            since: Ago::Minutes(3),
            cause: "The instance did not answer.".to_owned(),
        },
        PageLoad::Failed {
            cause: "The runs did not answer".to_owned(),
        },
        PageLoad::Refused(PolicyRefusal {
            rule: Rule::new("routines", "*", Action::Deny),
            source: PolicySource::Organisation,
            scope: "scheduled runs".to_owned(),
        }),
    ]
}

fn row(key: &str, state: ScheduledRunState) -> ScheduledRunRow {
    ScheduledRunRow {
        key: RowRef(key.to_owned()),
        title: format!("Run {key}"),
        routine: Some("Morning digest".to_owned()),
        state,
        trigger: RunTrigger::Schedule,
        attempt: None,
        started: Some(Ago::Minutes(12)),
        took_seconds: Some(95),
        reason: None,
        unread: state == ScheduledRunState::Done,
    }
}

fn facts(state: ScheduledRunState) -> RunFacts {
    RunFacts {
        row: row("r1", state),
        result: (state == ScheduledRunState::Done).then(|| "Three issues triaged.".to_owned()),
        log: Some("step 1\nstep 2".to_owned()),
        turns: Some(4),
        cost: Some("0.12 EUR".to_owned()),
        question: (state == ScheduledRunState::Asking).then(|| RunQuestion {
            id: RowRef("q1".to_owned()),
            text: "Push the branch?".to_owned(),
            choices: vec!["Yes".to_owned(), "No".to_owned()],
        }),
        conversation: RunConversation::ReadOnly,
        can_cancel: true,
        can_rerun: true,
        can_reply: true,
    }
}

struct ViewerApp {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    model: RunViewModel,
    reply: TextEdit,
    sent: Vec<RunViewIntent>,
}

impl ViewerApp {
    fn new(brand: Embedded, dark: bool, size: SizeClass, model: RunViewModel) -> Self {
        Self {
            brand,
            dark,
            size,
            model,
            reply: TextEdit::default(),
            sent: Vec::new(),
        }
    }
}

fn viewer_send(app: &mut ViewerApp, intent: RunViewIntent) {
    app.sent.push(intent);
}

fn reply_lens(app: &mut ViewerApp) -> &mut TextEdit {
    &mut app.reply
}

fn viewer(app: &ViewerApp, _: &mut Cx<ViewerApp>) -> El {
    let host = RunViewHost {
        reply: &app.reply,
        reply_lens,
        send: viewer_send,
        transcript: None,
    };
    run_viewer(tokens(app.brand, app.dark), &app.model, &host, app.size)
}

fn viewer_model(load: PageLoad, state: ScheduledRunState) -> RunViewModel {
    RunViewModel {
        load,
        run: Some(facts(state)),
        ..RunViewModel::default()
    }
}

fn tap<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

#[test]
fn scheduled_runs_the_viewer_draws_every_state_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in loads() {
                let app = ViewerApp::new(
                    brand,
                    dark,
                    size,
                    viewer_model(load.clone(), ScheduledRunState::Running),
                );
                let rt = run(app, viewer, window, dark);
                assert_still(&rt);
                assert_labelled(&rt);
                assert!(has(&rt, RUN_VIEW_KEY));
                match load {
                    PageLoad::Loading => assert!(has(&rt, "run-view-loading")),
                    PageLoad::Failed { .. } => assert!(has(&rt, "run-view-retry")),
                    PageLoad::Refused(_) => assert!(has(&rt, "run-view-ask")),
                    PageLoad::Empty => assert!(has(&rt, "run-view-empty")),
                    PageLoad::Offline => {
                        assert!(has(&rt, "run-view-offline") && has(&rt, "run-view-stop"));
                    },
                    PageLoad::Stale { .. } => assert!(has(&rt, "run-view-stale")),
                    PageLoad::Ready => assert!(has(&rt, "run-view-facts")),
                }
            }
        }
    }
}

#[test]
fn scheduled_runs_a_question_is_answered_by_a_choice() {
    let app = ViewerApp::new(
        BRAND,
        false,
        SizeClass::Regular,
        viewer_model(PageLoad::Ready, ScheduledRunState::Asking),
    );
    let mut rt = run(app, viewer, REGULAR, false);
    assert!(has(&rt, "run-view-question-q1"));
    assert!(
        !has(&rt, "run-view-reply"),
        "a waiting question takes the reply's place"
    );
    tap(&mut rt, "run-view-choice-1");
    rt.update(|app, _| assert_eq!(app.sent, vec![RunViewIntent::Answer(1)]));
}

#[test]
fn scheduled_runs_a_finished_run_offers_run_again_and_a_reply() {
    let app = ViewerApp::new(
        BRAND,
        false,
        SizeClass::Regular,
        viewer_model(PageLoad::Ready, ScheduledRunState::Done),
    );
    let mut rt = run(app, viewer, REGULAR, false);
    assert!(
        !has(&rt, "run-view-stop"),
        "a finished run cannot be stopped"
    );
    assert!(has(&rt, "run-view-reply"));
    assert!(has(&rt, "run-view-result-body"));
    rt.update(|app, _| app.reply = TextEdit::new("Now open a pull request"));
    rt.frame(0.0);
    tap(&mut rt, "run-view-reply-send");
    tap(&mut rt, "run-view-rerun");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![RunViewIntent::SendReply, RunViewIntent::Rerun]
        );
    });
}

#[test]
fn scheduled_runs_a_live_run_is_stopped_and_its_log_opens() {
    let app = ViewerApp::new(
        BRAND,
        false,
        SizeClass::Wide,
        viewer_model(PageLoad::Ready, ScheduledRunState::Running),
    );
    let mut rt = run(app, viewer, crate::views_support::WIDE, false);
    assert!(!has(&rt, "run-view-rerun"));
    assert!(
        has(&rt, "run-view-side"),
        "the facts stand beside the body at Wide"
    );
    tap(&mut rt, "run-view-stop");
    tap(&mut rt, "run-view-log-toggle");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![RunViewIntent::Cancel, RunViewIntent::ToggleLog]
        );
    });
}

struct PanelApp {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    model: RunsPanelModel,
    sent: Vec<RunsPanelIntent>,
}

fn panel_send(app: &mut PanelApp, intent: RunsPanelIntent) {
    app.sent.push(intent);
}

fn panel(app: &PanelApp, _: &mut Cx<PanelApp>) -> El {
    runs_panel(
        tokens(app.brand, app.dark),
        &app.model,
        panel_send,
        app.size,
    )
}

fn panel_model(load: PageLoad, filter: RunsFilter, locale: Locale) -> RunsPanelModel {
    RunsPanelModel {
        load,
        runs: vec![
            row("a", ScheduledRunState::Running),
            row("b", ScheduledRunState::Failed),
            row("c", ScheduledRunState::Done),
        ],
        routine: Some("Morning digest".to_owned()),
        filter,
        more: true,
        locale,
        ..RunsPanelModel::default()
    }
}

fn panel_app(brand: Embedded, dark: bool, size: SizeClass, model: RunsPanelModel) -> PanelApp {
    PanelApp {
        brand,
        dark,
        size,
        model,
        sent: Vec::new(),
    }
}

#[test]
fn scheduled_runs_the_panel_draws_every_state_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in loads() {
                let app = panel_app(
                    brand,
                    dark,
                    size,
                    panel_model(load.clone(), RunsFilter::All, Locale::En),
                );
                let rt = run(app, panel, window, dark);
                assert_still(&rt);
                assert_labelled(&rt);
                assert!(has(&rt, RUNS_PANEL_KEY));
                if matches!(
                    load,
                    PageLoad::Ready | PageLoad::Offline | PageLoad::Stale { .. }
                ) {
                    assert!(has(&rt, "run-a") && has(&rt, "runs-panel-live"));
                }
            }
        }
    }
}

#[test]
fn scheduled_runs_the_panel_filters_by_state_and_opens_a_run() {
    let app = panel_app(
        BRAND,
        false,
        SizeClass::Regular,
        panel_model(PageLoad::Ready, RunsFilter::Failed, Locale::En),
    );
    let mut rt = run(app, panel, REGULAR, false);
    assert!(has(&rt, "run-b"));
    assert!(!has(&rt, "run-a") && !has(&rt, "run-c"));
    assert_eq!(
        find(&rt, "runs-panel-heading").label.as_deref(),
        Some("Runs of Morning digest")
    );
    assert_eq!(
        find(&rt, "runs-panel-live").label.as_deref(),
        Some("1 running now")
    );
    tap(&mut rt, "run-b");
    tap(&mut rt, "runs-panel-filter-0");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![
                RunsPanelIntent::Open(RowRef("b".to_owned())),
                RunsPanelIntent::Filter(RunsFilter::All)
            ]
        );
    });
}

#[test]
fn scheduled_runs_the_panel_speaks_each_language() {
    let want = [
        (Locale::En, "Runs of Morning digest"),
        (Locale::Es, "Ejecuciones de Morning digest"),
        (Locale::Fr, "Exécutions de Morning digest"),
        (Locale::Nl, "Runs van Morning digest"),
    ];
    for (locale, heading) in want {
        let app = panel_app(
            BRAND,
            false,
            SizeClass::Regular,
            panel_model(PageLoad::Ready, RunsFilter::All, locale),
        );
        let rt = run(app, panel, REGULAR, false);
        assert_eq!(
            find(&rt, "runs-panel-heading").label.as_deref(),
            Some(heading)
        );
    }
}

#[test]
fn scheduled_runs_every_intent_has_a_palette_entry_in_each_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(run_view_bindings_in(locale).len(), 10);
        assert_eq!(runs_panel_bindings_in(locale).len(), 11);
    }
}
