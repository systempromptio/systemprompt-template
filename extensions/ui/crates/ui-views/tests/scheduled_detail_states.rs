// The Scheduled detail in every read state at every size, brand and scheme,
// its facts in words, its runs and history, and its empty sections.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::detail::{
    ENABLED_SWITCH_KEY, SCHEDULED_DETAIL_KEY, scheduled_detail_bindings,
};
use systemprompt_ui_views::scheduled::list::DELETE_DIALOG_KEY;
use systemprompt_ui_views::scheduled::model::ScheduledLoad;

use crate::scheduled_list_host::{ScheduledApp, detail, view};
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, run, sizes,
};

fn app(load: ScheduledLoad, size: SizeClass) -> ScheduledApp {
    let mut app = ScheduledApp::new(BRAND, false, size);
    app.showing_detail = true;
    app.detail = detail(load);
    app
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    let loads = [
        ScheduledLoad::Loading,
        ScheduledLoad::Ready,
        ScheduledLoad::Offline,
        ScheduledLoad::Failed {
            cause: "The scheduler did not answer.".to_owned(),
        },
        ScheduledLoad::Refused {
            reason: "Your role cannot see this task.".to_owned(),
        },
    ];
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in &loads {
                let mut a = app(load.clone(), size);
                a.brand = brand;
                a.dark = dark;
                let rt = run(a, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, SCHEDULED_DETAIL_KEY).role, "region");
                let ready = matches!(load, ScheduledLoad::Ready | ScheduledLoad::Offline);
                assert_eq!(has(&rt, ENABLED_SWITCH_KEY), ready);
            }
        }
    }
}

#[test]
fn the_facts_say_the_schedule_in_words() {
    let rt = run(
        app(ScheduledLoad::Ready, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    assert_eq!(
        find(&rt, "scheduled-fact-schedule")
            .label
            .unwrap_or_default(),
        "Schedule: Daily at 09:00 (Europe/Madrid). Next run: in 3 h. Runs on This computer."
    );
    assert_eq!(
        find(&rt, "scheduled-fact-credentials")
            .label
            .unwrap_or_default(),
        "Credentials used: ZENDESK_TOKEN"
    );
    assert_eq!(
        find(&rt, "scheduled-run-run1").label.unwrap_or_default(),
        "Done, 2 hours ago, 3 min"
    );
    assert_eq!(
        find(&rt, "scheduled-change-c1").label.unwrap_or_default(),
        "Ana changed the schedule, 3 days ago"
    );
}

#[test]
fn empty_sections_and_the_delete_confirm() {
    let mut a = app(ScheduledLoad::Ready, SizeClass::Wide);
    a.detail.runs.clear();
    a.detail.history.clear();
    a.detail.confirm = true;
    a.detail.locale = Locale::Es;
    let rt = run(a, view, REGULAR, false);
    assert_eq!(
        find(&rt, "scheduled-runs-empty").label.unwrap_or_default(),
        "Aún no hay ejecuciones."
    );
    assert_eq!(
        find(&rt, "scheduled-history-empty")
            .label
            .unwrap_or_default(),
        "Aún no hay cambios."
    );
    assert!(has(&rt, &format!("{DELETE_DIALOG_KEY}-dialog")));
    assert!(!scheduled_detail_bindings(Locale::Es).is_empty());
}
