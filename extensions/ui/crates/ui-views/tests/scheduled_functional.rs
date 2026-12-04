use systemprompt_ui_tour::probe::{has_state, keyed_node};
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Key, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::detail::{ENABLED_SWITCH_KEY, SCHEDULED_DETAIL_KEY};
use systemprompt_ui_views::scheduled::model::{RoutineState, ScheduledLoad};
use systemprompt_ui_views::transcript::RowRef;

use crate::scheduled_list_host::{ScheduledApp, detail, view};
use crate::views_support::{BRAND, REGULAR, find, focused, has, press, read, run};

const LAPTOP: (f32, f32) = (1000.0, 700.0);

fn app(load: ScheduledLoad) -> ScheduledApp {
    let mut app = ScheduledApp::new(BRAND, false, SizeClass::Regular);
    app.showing_detail = true;
    app.detail = detail(load);
    app
}

fn assert_fits<S: 'static>(rt: &Runtime<S>, window: (f32, f32)) {
    let all: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.rect[2] > 0.0)
        .collect();
    for e in &all {
        let key = e.key.clone().unwrap_or_default();
        assert!(
            e.rect[0] + e.rect[2] <= window.0 + 0.5,
            "{key} ends at {} past the window",
            e.rect[0] + e.rect[2]
        );
    }
    for card in all
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.ends_with("-card")))
    {
        let right = card.rect[0] + card.rect[2];
        for inner in all
            .iter()
            .filter(|e| e.path.len() > card.path.len() && e.path.starts_with(&card.path))
        {
            assert!(
                inner.rect[0] + inner.rect[2] <= right + 0.5,
                "{:?} ends past its card {:?}",
                inner.key,
                card.key
            );
        }
    }
}

fn states<S: 'static>(rt: &Runtime<S>, key: &str, state: &str) -> bool {
    let tree = rt.accessibility_json();
    keyed_node(&tree, key).is_some_and(|n| has_state(n, state))
}

fn tab_to<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    for _ in 0..80 {
        if focused(rt).as_deref() == Some(key) {
            return;
        }
        press(rt, Key::Tab);
    }
    assert_eq!(focused(rt).as_deref(), Some(key));
}

#[test]
fn detail_shows_its_title_in_its_region() {
    let rt = run(app(ScheduledLoad::Ready), view, REGULAR, false);
    let region = find(&rt, SCHEDULED_DETAIL_KEY);
    assert_eq!(region.role, "region");
    let title = find(&rt, "scheduled-detail-name");
    assert_eq!(title.role, "heading");
    assert_eq!(
        title.text.or(title.label).as_deref(),
        Some("Morning brief")
    );
    assert!(has(&rt, "scheduled-detail-actions"));
}

#[test]
fn detail_run_now_is_reached_by_tab_and_pressed_by_space() {
    let mut rt = run(app(ScheduledLoad::Ready), view, REGULAR, false);
    tab_to(&mut rt, "scheduled-run");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    let sent = read(&mut rt, |a| a.intents.clone());
    assert!(
        sent.contains(&ScheduledIntent::RunNow(RowRef("r1".to_owned()))),
        "sent {sent:?}"
    );
}

#[test]
fn detail_fits_its_cards_and_a_laptop_window() {
    let rt = run(app(ScheduledLoad::Ready), view, LAPTOP, false);
    assert!(has(&rt, "group-scheduled-facts"));
    assert_fits(&rt, LAPTOP);
}

#[test]
fn detail_enabled_switch_reads_its_state_and_keeps_focus() {
    let rt = run(app(ScheduledLoad::Ready), view, REGULAR, false);
    assert!(states(&rt, ENABLED_SWITCH_KEY, "checked"));
    let mut paused = app(ScheduledLoad::Ready);
    paused.detail.routine.state = RoutineState::Paused;
    let mut rt = run(paused, view, REGULAR, false);
    assert!(states(&rt, ENABLED_SWITCH_KEY, "unchecked"));
    tab_to(&mut rt, ENABLED_SWITCH_KEY);
    assert!(find(&rt, ENABLED_SWITCH_KEY).focused);
    assert_eq!(focused(&rt).as_deref(), Some(ENABLED_SWITCH_KEY));
}

#[test]
fn detail_empty_sections_say_so() {
    let mut a = app(ScheduledLoad::Ready);
    a.detail.runs.clear();
    a.detail.history.clear();
    let rt = run(a, view, LAPTOP, false);
    assert_eq!(
        find(&rt, "scheduled-runs-empty").label.as_deref(),
        Some("No runs yet.")
    );
    assert!(has(&rt, "scheduled-history-empty"));
    assert!(!has(&rt, "scheduled-run-run1"));
    assert_fits(&rt, LAPTOP);
}

#[test]
fn detail_failed_read_shows_the_callout_with_retry() {
    let failed = ScheduledLoad::Failed {
        cause: "The scheduler did not answer.".to_owned(),
    };
    let mut rt = run(app(failed), view, LAPTOP, false);
    assert!(has(&rt, "scheduled-failed"));
    assert!(!has(&rt, ENABLED_SWITCH_KEY));
    assert!(!has(&rt, "scheduled-run"));
    assert_eq!(find(&rt, SCHEDULED_DETAIL_KEY).role, "region");
    tab_to(&mut rt, "scheduled-retry");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(read(&mut rt, |a| a.intents.contains(&ScheduledIntent::Retry)));
}

#[test]
fn detail_loading_draws_its_skeleton() {
    let rt = run(app(ScheduledLoad::Loading), view, LAPTOP, false);
    assert_eq!(find(&rt, "scheduled-detail-loading").role, "status");
    assert!(has(&rt, "scheduled-detail-loading-row-0"));
}
