// The plans panel and the plans dock at every size, brand and scheme: the
// list of a conversation's plans in every read state, one plan open with
// its banner, the presses its standing allows and its three sections, the
// phases with the presses their status allows; the dock's decision with
// its options, own answer, Send and Later; the words in each language.

use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_models::session::time::Ago;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{PageLoad, PolicyRefusal, PolicySource};
use systemprompt_ui_views::plans::{
    PLAN_DOCK_KEY, PLANS_PANEL_KEY, PlanActivityLine, PlanAnswerState, PlanChangedFile, PlanCheck,
    PlanDecision, PlanDecisionStatus, PlanDetail, PlanDockHost, PlanDockIntent, PlanDockModel,
    PlanDockQuestion, PlanEvent, PlanExecutor, PlanFileView, PlanLevel, PlanModel, PlanOption,
    PlanPhaseChanges, PlanStanding, PlanStep, PlanStepStatus, PlanSummary, PlanTab, PlanWait,
    PlansPanelIntent, PlansPanelModel, chosen_model, plan_dock, plan_dock_bindings_in, plans_panel,
    plans_panel_bindings_in, step_actions,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{
    BRAND, REGULAR, assert_labelled, assert_still, find, has, matrix, run, sizes, tokens,
};

fn summary(standing: PlanStanding) -> PlanSummary {
    PlanSummary {
        dir: RowRef("plan-a".to_owned()),
        title: "Ship the export".to_owned(),
        standing,
        done: 1,
        total: 3,
        to_decide: 1,
        blocked: (standing == PlanStanding::Blocked).then(|| "02".to_owned()),
    }
}

fn step(n: &str, status: PlanStepStatus) -> PlanStep {
    PlanStep {
        id: RowRef(format!("s{n}")),
        number: n.to_owned(),
        title: format!("Phase {n}"),
        status,
        executor: PlanExecutor::Agent {
            model: "sonnet".to_owned(),
        },
        check: PlanCheck::Command {
            run: "cargo test".to_owned(),
        },
        round: Some(1),
        rounds: Some(3),
        wait: None,
        why: (status == PlanStepStatus::Blocked).then(|| "the check failed".to_owned()),
        minutes: Some(4),
        files: 2,
        needs_ok: false,
    }
}

fn detail(standing: PlanStanding) -> PlanDetail {
    PlanDetail {
        summary: summary(standing),
        goal: "Export every report as CSV.".to_owned(),
        level: PlanLevel::Medium,
        by_ai: true,
        steps: vec![
            step("01", PlanStepStatus::Done),
            step("02", PlanStepStatus::Blocked),
            step("03", PlanStepStatus::Person),
        ],
        decisions: vec![PlanDecision {
            id: RowRef("d1".to_owned()),
            question: "Which delimiter?".to_owned(),
            status: PlanDecisionStatus::Pending,
            options: vec![PlanOption {
                label: "Comma".to_owned(),
                detail: None,
            }],
            to: None,
            blocks: Some("03".to_owned()),
            answer: None,
        }],
        activity: vec![PlanActivityLine {
            at: Ago::Minutes(2),
            who: "ai".to_owned(),
            event: PlanEvent::Step {
                number: "02".to_owned(),
                status: PlanStepStatus::Blocked,
            },
        }],
        changes: Vec::new(),
    }
}

struct PanelApp {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    model: PlansPanelModel,
    sent: Vec<PlansPanelIntent>,
}

fn panel_send(app: &mut PanelApp, intent: PlansPanelIntent) {
    app.sent.push(intent);
}

fn panel(app: &PanelApp, _: &mut Cx<PanelApp>) -> El {
    plans_panel(
        tokens(app.brand, app.dark),
        &app.model,
        panel_send,
        app.size,
    )
}

fn panel_app(size: SizeClass, model: PlansPanelModel) -> PanelApp {
    PanelApp {
        brand: BRAND,
        dark: false,
        size,
        model,
        sent: Vec::new(),
    }
}

fn tap<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn loads() -> Vec<PageLoad> {
    vec![
        PageLoad::Loading,
        PageLoad::Ready,
        PageLoad::Offline,
        PageLoad::Empty,
        PageLoad::Stale {
            since: Ago::Minutes(3),
            cause: "No answer.".to_owned(),
        },
        PageLoad::Failed {
            cause: "The plans did not answer".to_owned(),
        },
        PageLoad::Refused(PolicyRefusal {
            rule: Rule::new("plans", "*", Action::Deny),
            source: PolicySource::Organisation,
            scope: "plans".to_owned(),
        }),
    ]
}

#[test]
fn plans_the_panel_draws_every_state_list_and_plan_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in loads() {
                for open in [None, Some(detail(PlanStanding::Blocked))] {
                    for tab in PlanTab::ALL {
                        let model = PlansPanelModel {
                            load: load.clone(),
                            plans: vec![summary(PlanStanding::Blocked)],
                            open: open.clone(),
                            tab,
                            ..PlansPanelModel::default()
                        };
                        let app = PanelApp {
                            brand,
                            dark,
                            size,
                            model,
                            sent: Vec::new(),
                        };
                        let rt = run(app, panel, window, dark);
                        assert_still(&rt);
                        assert_labelled(&rt);
                        assert!(has(&rt, PLANS_PANEL_KEY));
                        match (&load, &open) {
                            (PageLoad::Loading, _) => assert!(has(&rt, "plans-panel-loading")),
                            (PageLoad::Failed { .. }, _) => assert!(has(&rt, "plans-panel-retry")),
                            (PageLoad::Refused(_), _) => assert!(has(&rt, "plans-panel-ask")),
                            (PageLoad::Empty, _) => assert!(has(&rt, "plans-panel-empty")),
                            (_, None) => assert!(has(&rt, "plan-plan-a")),
                            (_, Some(_)) => {
                                assert!(has(&rt, "plan-section") && has(&rt, "plan-banner"));
                            },
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn plans_a_draft_is_activated_or_sent_back_for_changes() {
    let model = PlansPanelModel {
        load: PageLoad::Ready,
        open: Some(detail(PlanStanding::Draft)),
        runner: true,
        ..PlansPanelModel::default()
    };
    let mut rt = run(panel_app(SizeClass::Regular, model), panel, REGULAR, false);
    assert!(!has(&rt, "plan-step-s02-retry"), "nothing runs in a draft");
    tap(&mut rt, "plan-activate");
    tap(&mut rt, "plan-revise");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![PlansPanelIntent::Activate, PlansPanelIntent::Revise]
        );
    });
}

#[test]
fn plans_each_phase_offers_what_its_status_allows() {
    let model = PlansPanelModel {
        load: PageLoad::Ready,
        open: Some(detail(PlanStanding::Blocked)),
        runner: true,
        ..PlansPanelModel::default()
    };
    let mut rt = run(panel_app(SizeClass::Regular, model), panel, REGULAR, false);
    assert!(
        !has(&rt, "plan-step-s01-actions"),
        "a done phase has nothing to press"
    );
    assert!(has(&rt, "plan-step-s02-why"));
    tap(&mut rt, "plan-step-s02-retry");
    tap(&mut rt, "plan-step-s03-done");
    tap(&mut rt, "plan-all");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![
                PlansPanelIntent::RetryStep(RowRef("s02".to_owned())),
                PlansPanelIntent::MarkDone(RowRef("s03".to_owned())),
                PlansPanelIntent::RunAll,
            ]
        );
    });
}

#[test]
fn plans_without_a_runner_the_presses_stay_and_the_reason_is_said() {
    let model = PlansPanelModel {
        load: PageLoad::Ready,
        open: Some(detail(PlanStanding::Blocked)),
        ..PlansPanelModel::default()
    };
    let mut rt = run(panel_app(SizeClass::Regular, model), panel, REGULAR, false);
    assert!(has(&rt, "plan-no-runner"), "the reason is drawn");
    tap(&mut rt, "plan-step-s02-retry");
    tap(&mut rt, "plan-all");
    tap(&mut rt, "plan-step-s03-done");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![
                PlansPanelIntent::RetryStep(RowRef("s02".to_owned())),
                PlansPanelIntent::RunAll,
                PlansPanelIntent::MarkDone(RowRef("s03".to_owned())),
            ],
            "the host answers Withheld; nothing is hidden"
        );
    });
}

#[test]
fn plans_the_panel_speaks_each_language() {
    let want = [
        (Locale::En, "Plans"),
        (Locale::Es, "Planes"),
        (Locale::Fr, "Plans"),
        (Locale::Nl, "Plannen"),
    ];
    for (locale, title) in want {
        let model = PlansPanelModel {
            load: PageLoad::Ready,
            locale,
            ..PlansPanelModel::default()
        };
        let rt = run(panel_app(SizeClass::Regular, model), panel, REGULAR, false);
        assert_eq!(
            find(&rt, "plans-panel-heading").label.as_deref(),
            Some(title)
        );
        assert_eq!(plans_panel_bindings_in(locale).len(), 27);
        assert_eq!(plan_dock_bindings_in(locale).len(), 4);
    }
}

struct DockApp {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    model: PlanDockModel,
    own: TextEdit,
    sent: Vec<PlanDockIntent>,
}

fn dock_send(app: &mut DockApp, intent: PlanDockIntent) {
    app.sent.push(intent);
}

fn own_lens(app: &mut DockApp) -> &mut TextEdit {
    &mut app.own
}

fn dock(app: &DockApp, _: &mut Cx<DockApp>) -> El {
    let host = PlanDockHost {
        own: &app.own,
        own_lens,
        send: dock_send,
    };
    let drawn = plan_dock(tokens(app.brand, app.dark), &app.model, &host, app.size);
    col().key("dock-host").children(drawn)
}

fn question() -> PlanDockQuestion {
    PlanDockQuestion {
        key: RowRef("plan-a\nd1".to_owned()),
        plan: "Ship the export".to_owned(),
        question: "Which delimiter?".to_owned(),
        to: Some("Ana".to_owned()),
        blocks: Some("03".to_owned()),
        options: vec![
            PlanOption {
                label: "Comma".to_owned(),
                detail: None,
            },
            PlanOption {
                label: "Tab".to_owned(),
                detail: Some("For spreadsheets".to_owned()),
            },
        ],
        file: "001-delimiter.md".to_owned(),
    }
}

#[test]
fn plans_the_dock_asks_one_decision_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for answer in [
                PlanAnswerState::Idle,
                PlanAnswerState::Sending,
                PlanAnswerState::Failed {
                    reason: "refused".to_owned(),
                },
            ] {
                let model = PlanDockModel {
                    current: Some(question()),
                    more: 2,
                    answer: answer.clone(),
                    locale: Locale::En,
                };
                let app = DockApp {
                    brand,
                    dark,
                    size,
                    model,
                    own: TextEdit::default(),
                    sent: Vec::new(),
                };
                let rt = run(app, dock, window, dark);
                assert_still(&rt);
                assert_labelled(&rt);
                assert!(has(&rt, PLAN_DOCK_KEY) && has(&rt, "plan-dock-position"));
                assert_eq!(
                    has(&rt, "plan-dock-failed"),
                    matches!(answer, PlanAnswerState::Failed { .. })
                );
            }
        }
    }
}

#[test]
fn plans_the_dock_picks_an_option_puts_away_and_draws_nothing_without_a_decision() {
    let model = PlanDockModel {
        current: Some(question()),
        ..PlanDockModel::default()
    };
    let app = DockApp {
        brand: BRAND,
        dark: false,
        size: SizeClass::Regular,
        model,
        own: TextEdit::default(),
        sent: Vec::new(),
    };
    let mut rt = run(app, dock, REGULAR, false);
    assert!(
        !has(&rt, "plan-dock-position"),
        "alone, it says no position"
    );
    tap(&mut rt, "plan-dock-option-1");
    tap(&mut rt, "plan-dock-later");
    rt.update(|app, _| app.own = TextEdit::new("Semicolon"));
    rt.frame(0.0);
    tap(&mut rt, "plan-dock-send");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![
                PlanDockIntent::Pick(1),
                PlanDockIntent::Later,
                PlanDockIntent::Send
            ]
        );
        app.model.current = None;
    });
    rt.frame(0.0);
    assert!(!has(&rt, PLAN_DOCK_KEY));
}

fn waiting(n: &str, status: PlanStepStatus, wait: Option<PlanWait>) -> PlanStep {
    PlanStep {
        wait,
        ..step(n, status)
    }
}

fn waits() -> PlanDetail {
    let mut plan = detail(PlanStanding::Waiting);
    plan.steps = vec![
        waiting(
            "04",
            PlanStepStatus::Waiting,
            Some(PlanWait::Decision {
                question: "Which delimiter?".to_owned(),
            }),
        ),
        waiting(
            "05",
            PlanStepStatus::Waiting,
            Some(PlanWait::Check {
                detail: "cargo was not found".to_owned(),
            }),
        ),
        waiting("06", PlanStepStatus::Pending, Some(PlanWait::OtherPlan)),
        waiting("07", PlanStepStatus::Pending, None),
        waiting(
            "08",
            PlanStepStatus::Waiting,
            Some(PlanWait::Answered {
                question: "Which delimiter?".to_owned(),
            }),
        ),
    ];
    plan
}

#[test]
fn plans_each_waiting_phase_says_why_it_waits_and_offers_what_it_allows() {
    let model = PlansPanelModel {
        load: PageLoad::Ready,
        open: Some(waits()),
        ..PlansPanelModel::default()
    };
    let rt = run(panel_app(SizeClass::Regular, model), panel, REGULAR, false);
    for n in ["04", "05", "06", "07", "08"] {
        assert!(
            has(&rt, &format!("plan-step-s{n}-wait")),
            "phase {n} says why"
        );
    }
    assert!(!has(&rt, "plan-step-s04-run"), "a decision holds it");
    assert!(
        has(&rt, "plan-step-s05-retry"),
        "a check that could not run is retried"
    );
    assert!(
        has(&rt, "plan-step-s08-run"),
        "an answered decision runs it on"
    );
    let plan = waits();
    let id = |n: &str| RowRef(format!("s{n}"));
    assert_eq!(
        step_actions(&plan.steps[0], PlanStanding::Waiting),
        vec![PlansPanelIntent::CancelStep(id("04"))]
    );
    assert_eq!(
        step_actions(&plan.steps[1], PlanStanding::Waiting),
        vec![
            PlansPanelIntent::RetryStep(id("05")),
            PlansPanelIntent::CancelStep(id("05"))
        ]
    );
    assert_eq!(step_actions(&plan.steps[0], PlanStanding::Draft).len(), 0);
}

#[test]
fn plans_a_press_carried_out_is_busy_and_the_rest_wait() {
    let model = PlansPanelModel {
        load: PageLoad::Ready,
        open: Some(detail(PlanStanding::Blocked)),
        runner: true,
        busy: true,
        pressing: Some(PlansPanelIntent::RunAll),
        ..PlansPanelModel::default()
    };
    let mut rt = run(panel_app(SizeClass::Regular, model), panel, REGULAR, false);
    tap(&mut rt, "plan-all");
    tap(&mut rt, "plan-next");
    tap(&mut rt, "plan-step-s02-retry");
    rt.update(|app, _| assert!(app.sent.is_empty(), "nothing goes twice"));
}

#[test]
fn plans_a_retry_offers_three_models_with_the_phase_model_chosen() {
    let model = PlansPanelModel {
        load: PageLoad::Ready,
        open: Some(detail(PlanStanding::Blocked)),
        runner: true,
        ..PlansPanelModel::default()
    };
    let plan = detail(PlanStanding::Blocked);
    assert_eq!(chosen_model(&model, &plan.steps[1]), PlanModel::Sonnet);
    let mut rt = run(panel_app(SizeClass::Regular, model), panel, REGULAR, false);
    for name in ["haiku", "sonnet", "opus"] {
        assert!(has(&rt, &format!("plan-step-s02-model-{name}")));
    }
    assert_eq!(
        find(&rt, "plan-step-s02-model-sonnet").label.as_deref(),
        Some("Sonnet, chosen")
    );
    assert!(
        !has(&rt, "plan-step-s03-models"),
        "only a retry picks a model"
    );
    tap(&mut rt, "plan-step-s02-model-opus");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![PlansPanelIntent::PickModel(
                RowRef("s02".to_owned()),
                PlanModel::Opus
            )]
        );
        app.model.picks = vec![(RowRef("s02".to_owned()), PlanModel::Opus)];
        let plan = detail(PlanStanding::Blocked);
        assert_eq!(chosen_model(&app.model, &plan.steps[1]), PlanModel::Opus);
    });
}

fn changed() -> PlanDetail {
    let mut plan = detail(PlanStanding::Active);
    let long: Vec<String> = (0..12).map(|i| format!("line {i}")).collect();
    plan.changes = vec![
        PlanPhaseChanges {
            id: RowRef("s01".to_owned()),
            number: "01".to_owned(),
            title: "Phase 01".to_owned(),
            files: vec![
                PlanChangedFile {
                    path: "src/export.rs".to_owned(),
                    added: Some(3),
                    removed: Some(1),
                },
                PlanChangedFile {
                    path: "README.md".to_owned(),
                    added: None,
                    removed: None,
                },
            ],
            result: Some(long.join("\n")),
        },
        PlanPhaseChanges {
            id: RowRef("s02".to_owned()),
            number: "02".to_owned(),
            title: "Phase 02".to_owned(),
            files: Vec::new(),
            result: None,
        },
    ];
    plan
}

#[test]
fn plans_changes_list_each_phase_files_with_counts_and_open_its_files() {
    let model = PlansPanelModel {
        load: PageLoad::Ready,
        open: Some(changed()),
        tab: PlanTab::Changes,
        ..PlansPanelModel::default()
    };
    let mut rt = run(panel_app(SizeClass::Regular, model), panel, REGULAR, false);
    assert_eq!(
        find(&rt, "plan-changes-s01-file-0").label.as_deref(),
        Some("src/export.rs, 3 lines added, 1 removed")
    );
    assert_eq!(
        find(&rt, "plan-changes-s01-file-1").label.as_deref(),
        Some("README.md")
    );
    assert!(has(&rt, "plan-changes-s02-none"));
    tap(&mut rt, "plan-changes-s01-result");
    tap(&mut rt, "plan-changes-s02-phase");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![
                PlansPanelIntent::View(RowRef("phases/s01/result.md".to_owned())),
                PlansPanelIntent::View(RowRef("phases/s02/phase.md".to_owned())),
            ]
        );
    });
    for (text, key) in [
        (Some("# Result".to_owned()), "plan-viewer-text"),
        (Some(String::new()), "plan-viewer-empty"),
        (None, "plan-viewer-unreadable"),
    ] {
        let model = PlansPanelModel {
            load: PageLoad::Ready,
            open: Some(changed()),
            tab: PlanTab::Changes,
            viewer: Some(PlanFileView {
                name: RowRef("phases/s01/result.md".to_owned()),
                text,
            }),
            ..PlansPanelModel::default()
        };
        let mut rt = run(panel_app(SizeClass::Regular, model), panel, REGULAR, false);
        assert!(has(&rt, key));
        tap(&mut rt, "plan-viewer-close");
        rt.update(|app, _| assert_eq!(app.sent, vec![PlansPanelIntent::CloseView]));
    }
}

fn dock_app(model: PlanDockModel) -> DockApp {
    DockApp {
        brand: BRAND,
        dark: false,
        size: SizeClass::Regular,
        model,
        own: TextEdit::default(),
        sent: Vec::new(),
    }
}

#[test]
fn plans_the_dock_offers_a_retry_after_a_failure_and_refuses_a_stale_answer() {
    let failed = PlanDockModel {
        current: Some(question()),
        answer: PlanAnswerState::Failed {
            reason: "disk full".to_owned(),
        },
        ..PlanDockModel::default()
    };
    let mut rt = run(dock_app(failed), dock, REGULAR, false);
    assert!(has(&rt, "plan-dock-failed"));
    tap(&mut rt, "plan-dock-retry");
    rt.update(|app, _| assert_eq!(app.sent, vec![PlanDockIntent::Retry]));
    let stale = PlanDockModel {
        current: Some(question()),
        answer: PlanAnswerState::Stale,
        ..PlanDockModel::default()
    };
    let rt = run(dock_app(stale), dock, REGULAR, false);
    assert!(has(&rt, "plan-dock-stale"));
    assert!(
        !has(&rt, "plan-dock-retry"),
        "a stale answer is not sent again"
    );
}
