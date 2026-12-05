// The Scheduled list in every read state at every size, brand and scheme;
// what its tabs, filters, search and sort leave; its rows, menu, bulk bar
// and delete confirm; and its words in each language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::scheduled::list::{
    DELETE_DIALOG_KEY, ROUTINES_TABLE_KEY, SCHEDULED_LIST_KEY, scheduled_list_bindings, visible,
};
use systemprompt_ui_views::scheduled::model::{
    DeleteAsk, ListOrder, RoutineSort, ScheduledLoad, ScheduledTab,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::scheduled_list_host::{ScheduledApp, list, view};
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, run, sizes,
};

fn loads() -> Vec<ScheduledLoad> {
    vec![
        ScheduledLoad::Loading,
        ScheduledLoad::Ready,
        ScheduledLoad::Offline,
        ScheduledLoad::Failed {
            cause: "The scheduler did not answer.".to_owned(),
        },
        ScheduledLoad::Refused {
            reason: "Your role cannot see scheduled tasks.".to_owned(),
        },
    ]
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in loads() {
                let mut app = ScheduledApp::new(brand, dark, size);
                app.list = list(load.clone());
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, SCHEDULED_LIST_KEY).role, "region");
                match load {
                    ScheduledLoad::Loading => {
                        assert_eq!(find(&rt, "scheduled-loading").role, "status");
                    },
                    ScheduledLoad::Ready => assert!(has(&rt, "routine-r1")),
                    ScheduledLoad::Offline => {
                        assert!(has(&rt, "scheduled-offline"));
                        assert!(has(&rt, "routine-r1"));
                    },
                    ScheduledLoad::Failed { .. } => assert!(has(&rt, "scheduled-failed")),
                    ScheduledLoad::Refused { .. } => assert!(has(&rt, "scheduled-refused")),
                }
            }
        }
    }
}

#[test]
fn a_row_says_its_status_next_and_last_run() {
    let rt = run(
        ScheduledApp::new(
            BRAND,
            false,
            systemprompt_ui_views::frame::SizeClass::Regular,
        ),
        view,
        REGULAR,
        false,
    );
    let row = find(&rt, "routine-r2").label.unwrap_or_default();
    assert_eq!(
        row,
        "Weekly report, Last run failed, Next run: in 40 min, Last run: Run failed · yesterday, Ana"
    );
    assert_eq!(find(&rt, ROUTINES_TABLE_KEY).role, "table");
    assert!(has(&rt, "routine-r2-more"));
}

#[test]
fn tabs_filters_search_and_sort_narrow_the_list() {
    let ids = |m: &systemprompt_ui_views::scheduled::model::ScheduledList| {
        visible(m)
            .iter()
            .map(|r| r.id.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    let mut m = list(ScheduledLoad::Ready);
    assert_eq!(ids(&m), ["r4", "r1", "r2"]);
    m.tab = ScheduledTab::Shared;
    assert_eq!(ids(&m), ["r3"]);
    m.tab = ScheduledTab::Paused;
    assert_eq!(ids(&m), ["r4"]);
    m.tab = ScheduledTab::Mine;
    m.states = Pick::Some(vec!["failing".to_owned()]);
    assert_eq!(ids(&m), ["r2"]);
    m.states = Pick::All;
    m.search = "BRIEF".to_owned();
    assert_eq!(ids(&m), ["r1"]);
    m.search.clear();
    m.order = ListOrder {
        by: RoutineSort::NextRun,
        descending: false,
    };
    assert_eq!(ids(&m), ["r2", "r1", "r4"]);
    m.tab = ScheduledTab::Cloud;
    m.owners = Pick::Some(vec!["Ana".to_owned()]);
    assert_eq!(ids(&m).len(), 0);
}

#[test]
fn selection_shows_the_bulk_bar_and_delete_asks_first() {
    let mut app = ScheduledApp::new(
        BRAND,
        false,
        systemprompt_ui_views::frame::SizeClass::Regular,
    );
    app.list.selected = vec![RowRef("r1".to_owned()), RowRef("r2".to_owned())];
    app.list.confirm = Some(DeleteAsk::Selected);
    let rt = run(app, view, REGULAR, false);
    assert_eq!(find(&rt, "scheduled-bulk").role, "toolbar");
    assert_eq!(
        find(&rt, "scheduled-bulk-count").label.unwrap_or_default(),
        "2 selected"
    );
    assert!(has(&rt, &format!("{DELETE_DIALOG_KEY}-dialog")));
    assert!(has(&rt, "scheduled-delete-cancel"));
}

#[test]
fn the_row_menu_opens_with_its_actions() {
    let mut app = ScheduledApp::new(
        BRAND,
        false,
        systemprompt_ui_views::frame::SizeClass::Regular,
    );
    app.list.menu = Some(RowRef("r4".to_owned()));
    let rt = run(app, view, REGULAR, false);
    assert!(has(&rt, "routine-r4-run"));
    assert!(has(&rt, "routine-r4-resume"));
    assert!(has(&rt, "routine-r4-duplicate"));
    assert!(has(&rt, "routine-r4-delete"));
}

#[test]
fn the_list_speaks_each_language() {
    let want = [
        (Locale::En, "No tasks match these filters."),
        (Locale::Es, "Ninguna tarea coincide con estos filtros."),
        (Locale::Fr, "Aucune tâche ne correspond à ces filtres."),
        (Locale::Nl, "Geen taken voldoen aan deze filters."),
    ];
    for (locale, none) in want {
        let mut app = ScheduledApp::new(
            BRAND,
            false,
            systemprompt_ui_views::frame::SizeClass::Regular,
        );
        app.list.locale = locale;
        app.list.search = "nothing like this".to_owned();
        let rt = run(app, view, REGULAR, false);
        assert_eq!(find(&rt, "scheduled-empty").label.unwrap_or_default(), none);
        assert_ne!(scheduled_list_bindings(locale).len(), 0);
    }
}
