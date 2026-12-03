// The update views at every size, brand and scheme: the pill in every
// phase (none while quiet or held back by the rollout), the flow dialog in
// every stage and notes state with the presses each allows, the required
// path with no dismiss, the keep-running row and its first-close note, the
// update part of About, and the words in each language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, col};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::update::{
    KEEP_RUNNING_KEY, KEEP_RUNNING_NOTE_KEY, KeepRunningModel, UPDATE_ABOUT_KEY, UPDATE_FLOW_KEY,
    UPDATE_PILL_KEY, UpdateAboutModel, UpdateAboutStatus, UpdateFlowIntent, UpdateFlowModel,
    UpdateFlowStage, UpdateNotes, UpdatePillModel, UpdatePillPhase, keep_running_note,
    keep_running_row, update_about, update_flow, update_flow_bindings_in, update_pill,
};

use crate::views_support::{
    BRAND, assert_labelled, assert_still, find, has, matrix, run, sizes, tokens,
};

struct App {
    dark: bool,
    brand: systemprompt_ui_views::components::theme::Embedded,
    size: SizeClass,
    pill: UpdatePillModel,
    flow: UpdateFlowModel,
    keep: KeepRunningModel,
    about: UpdateAboutModel,
    sent: Vec<UpdateFlowIntent>,
}

fn send(app: &mut App, intent: UpdateFlowIntent) {
    app.sent.push(intent);
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, app.dark);
    let mut layer = Vec::new();
    update_flow(t, &app.flow, send, app.size, &mut layer);
    keep_running_note(t, &app.keep, send, &mut layer);
    let page = col()
        .key("page")
        .w_full()
        .children(update_pill(t, &app.pill, send, app.size))
        .child(keep_running_row(t, &app.keep, send))
        .child(update_about(t, &app.about, send, app.size));
    root(page, layer)
}

fn app(size: SizeClass) -> App {
    App {
        dark: false,
        brand: BRAND,
        size,
        pill: UpdatePillModel::default(),
        flow: UpdateFlowModel {
            version: "1.4.0".to_owned(),
            current: "1.3.2".to_owned(),
            ..UpdateFlowModel::default()
        },
        keep: KeepRunningModel {
            app: "Enterprise Demo".to_owned(),
            ..KeepRunningModel::default()
        },
        about: UpdateAboutModel {
            app: "Enterprise Demo".to_owned(),
            version: "1.3.2".to_owned(),
            channel: "stable".to_owned(),
            ..UpdateAboutModel::default()
        },
        sent: Vec::new(),
    }
}

fn tap(rt: &mut Runtime<App>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn sent(rt: &mut Runtime<App>) -> Vec<UpdateFlowIntent> {
    crate::views_support::read(rt, |a| a.sent.clone())
}

fn phases() -> Vec<UpdatePillPhase> {
    let v = || "1.4.0".to_owned();
    vec![
        UpdatePillPhase::Quiet,
        UpdatePillPhase::Held { version: v() },
        UpdatePillPhase::Available { version: v() },
        UpdatePillPhase::Downloading {
            version: v(),
            percent: None,
        },
        UpdatePillPhase::Downloading {
            version: v(),
            percent: Some(42),
        },
        UpdatePillPhase::Ready { version: v() },
        UpdatePillPhase::Required {
            version: v(),
            seconds_left: 95,
        },
        UpdatePillPhase::Installing { version: v() },
        UpdatePillPhase::Failed { version: v() },
    ]
}

#[test]
fn update_the_pill_draws_every_phase_and_hides_a_held_version() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for phase in phases() {
                let mut a = app(size);
                a.brand = brand;
                a.dark = dark;
                let hidden = matches!(phase, UpdatePillPhase::Quiet | UpdatePillPhase::Held { .. });
                a.pill.phase = phase;
                let rt = run(a, view, window, dark);
                assert_still(&rt);
                assert_labelled(&rt);
                assert_eq!(has(&rt, UPDATE_PILL_KEY), !hidden);
            }
        }
    }
}

#[test]
fn update_the_pill_says_progress_and_countdown_and_retries_a_failure() {
    let mut a = app(SizeClass::Regular);
    a.pill.phase = UpdatePillPhase::Required {
        version: "1.4.0".to_owned(),
        seconds_left: 95,
    };
    let rt = run(a, view, crate::views_support::REGULAR, false);
    let pill = find(&rt, UPDATE_PILL_KEY);
    assert!(pill.label.as_deref().is_some_and(|l| l.contains("1:35")));
    let mut a = app(SizeClass::Regular);
    a.pill.phase = UpdatePillPhase::Downloading {
        version: "1.4.0".to_owned(),
        percent: Some(42),
    };
    let rt = run(a, view, crate::views_support::REGULAR, false);
    let pill = find(&rt, UPDATE_PILL_KEY);
    assert!(pill.label.as_deref().is_some_and(|l| l.contains("42")));
    let mut a = app(SizeClass::Regular);
    a.pill.phase = UpdatePillPhase::Failed {
        version: "1.4.0".to_owned(),
    };
    let mut rt = run(a, view, crate::views_support::REGULAR, false);
    tap(&mut rt, UPDATE_PILL_KEY);
    assert_eq!(sent(&mut rt), vec![UpdateFlowIntent::Retry]);
}

fn stages() -> Vec<UpdateFlowStage> {
    vec![
        UpdateFlowStage::Ready,
        UpdateFlowStage::Downloading { percent: None },
        UpdateFlowStage::Downloading { percent: Some(60) },
        UpdateFlowStage::Tonight,
        UpdateFlowStage::OnQuit,
        UpdateFlowStage::Installing,
        UpdateFlowStage::Failed {
            reason: "The disk is full".to_owned(),
        },
    ]
}

fn notes() -> Vec<UpdateNotes> {
    vec![
        UpdateNotes::Loading,
        UpdateNotes::Ready(vec!["Faster sync".to_owned(), "A new Drive".to_owned()]),
        UpdateNotes::Empty,
        UpdateNotes::Offline,
        UpdateNotes::Refused,
        UpdateNotes::Failed {
            reason: "No answer".to_owned(),
        },
    ]
}

#[test]
fn update_the_flow_draws_every_stage_and_notes_state_at_every_size() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for stage in stages() {
                for note in notes() {
                    for required in [None, Some(300)] {
                        let mut a = app(size);
                        a.brand = brand;
                        a.dark = dark;
                        a.flow.open = true;
                        a.flow.stage = stage.clone();
                        a.flow.notes = note.clone();
                        a.flow.required = required;
                        let rt = run(a, view, window, dark);
                        assert_still(&rt);
                        assert_labelled(&rt);
                        assert!(
                            has(&rt, &format!("{UPDATE_FLOW_KEY}-dialog"))
                                && has(&rt, "update-notes")
                        );
                        assert_eq!(has(&rt, "update-flow-countdown"), required.is_some());
                        if required.is_some() {
                            assert!(!has(&rt, "update-flow-later"));
                            assert!(!has(&rt, "update-flow-tonight"));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn update_the_ready_flow_offers_later_tonight_on_quit_and_restart() {
    for (key, intent) in [
        ("update-flow-later", UpdateFlowIntent::Later),
        ("update-flow-tonight", UpdateFlowIntent::Tonight),
        ("update-flow-on-quit", UpdateFlowIntent::OnQuit),
        ("update-flow-restart", UpdateFlowIntent::RestartNow),
    ] {
        let mut a = app(SizeClass::Compact);
        a.flow.open = true;
        let mut rt = run(a, view, crate::views_support::COMPACT, false);
        tap(&mut rt, key);
        assert_eq!(sent(&mut rt), vec![intent], "{key}");
    }
}

#[test]
fn update_a_required_update_is_not_dismissed_by_escape() {
    let mut a = app(SizeClass::Regular);
    a.flow.open = true;
    a.flow.required = Some(30);
    let mut rt = run(a, view, crate::views_support::REGULAR, false);
    crate::views_support::press(
        &mut rt,
        systemprompt_ui_views::components::theme::rune::Key::Escape,
    );
    assert_eq!(sent(&mut rt), Vec::<UpdateFlowIntent>::new());
    tap(&mut rt, "update-flow-restart");
    assert_eq!(sent(&mut rt), vec![UpdateFlowIntent::RestartNow]);
}

#[test]
fn update_a_failed_flow_retries() {
    let mut a = app(SizeClass::Wide);
    a.flow.open = true;
    a.flow.stage = UpdateFlowStage::Failed {
        reason: "No space".to_owned(),
    };
    let mut rt = run(a, view, crate::views_support::WIDE, false);
    assert!(has(&rt, "update-flow-failed"));
    tap(&mut rt, "update-flow-retry");
    assert_eq!(sent(&mut rt), vec![UpdateFlowIntent::Retry]);
}

#[test]
fn update_keep_running_row_toggles_and_the_first_close_note_answers() {
    let mut a = app(SizeClass::Regular);
    a.keep.first_close = true;
    a.keep.on = true;
    let mut rt = run(a, view, crate::views_support::REGULAR, false);
    assert!(has(&rt, KEEP_RUNNING_KEY) && has(&rt, &format!("{KEEP_RUNNING_NOTE_KEY}-dialog")));
    assert_labelled(&rt);
    tap(&mut rt, "keep-running-quit");
    assert_eq!(sent(&mut rt), vec![UpdateFlowIntent::QuitInstead]);
    let mut rt = run(
        app(SizeClass::Regular),
        view,
        crate::views_support::REGULAR,
        false,
    );
    assert!(!has(&rt, &format!("{KEEP_RUNNING_NOTE_KEY}-dialog")));
    tap(&mut rt, KEEP_RUNNING_KEY);
    assert_eq!(sent(&mut rt), vec![UpdateFlowIntent::ToggleKeepRunning]);
}

#[test]
fn update_about_shows_version_channel_cohort_and_the_button_for_its_status() {
    let statuses = [
        UpdateAboutStatus::Hidden,
        UpdateAboutStatus::Idle,
        UpdateAboutStatus::Checking,
        UpdateAboutStatus::Current,
        UpdateAboutStatus::Failed,
        UpdateAboutStatus::Downloading {
            version: "1.4.0".to_owned(),
        },
        UpdateAboutStatus::Available {
            version: "1.4.0".to_owned(),
            install: true,
        },
        UpdateAboutStatus::Available {
            version: "1.4.0".to_owned(),
            install: false,
        },
    ];
    for (size, window) in sizes() {
        for status in statuses.clone() {
            let mut a = app(size);
            a.about.cohort = Some("early".to_owned());
            let hidden = status == UpdateAboutStatus::Hidden;
            a.about.status = status;
            let rt = run(a, view, window, false);
            assert_still(&rt);
            assert_labelled(&rt);
            assert!(has(&rt, UPDATE_ABOUT_KEY) && has(&rt, "update-about-cohort"));
            assert_eq!(has(&rt, "update-about-action"), !hidden);
        }
    }
    let mut a = app(SizeClass::Regular);
    a.about.status = UpdateAboutStatus::Available {
        version: "1.4.0".to_owned(),
        install: false,
    };
    let mut rt = run(a, view, crate::views_support::REGULAR, false);
    tap(&mut rt, "update-about-action");
    assert_eq!(sent(&mut rt), vec![UpdateFlowIntent::DownloadPage]);
}

#[test]
fn update_every_language_names_every_command() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let table = update_flow_bindings_in(locale);
        assert_eq!(table.len(), 12);
        let mut a = app(SizeClass::Regular);
        a.flow.open = true;
        a.flow.locale = locale;
        a.pill.locale = locale;
        a.pill.phase = UpdatePillPhase::Ready {
            version: "1.4.0".to_owned(),
        };
        let rt = run(a, view, crate::views_support::REGULAR, false);
        assert_labelled(&rt);
    }
}
