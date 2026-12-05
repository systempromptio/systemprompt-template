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
