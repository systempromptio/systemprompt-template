//! The routine form's agents and clock: it offers the primary agents the
//! engine found, takes those read while it is open, and reads the time the
//! host's poll gives it.

use chrono::{TimeZone, Utc};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::form::FormAgent;
use systemprompt_ui_views::settings::{AgentRow, CatalogSource};
use systemprompt_ui_views::transcript::RowRef;

use super::super::scheduled::{ID, follow_form, intent};
use super::super::settings_agents::HeldCatalog;
use super::super::{LiveApp, intents};
use super::signed_in;

fn agent(name: &str, primary: bool) -> AgentRow {
    AgentRow {
        id: RowRef(name.to_owned()),
        name: name.to_owned(),
        source: CatalogSource::Project,
        description: None,
        primary,
    }
}

fn hold(app: &mut LiveApp) {
    app.settings.catalog.held = Some(HeldCatalog {
        agents: vec![agent("build", true), agent("explore", false)],
        skills: Vec::new(),
        default: None,
    });
}

fn form_agents(app: &LiveApp) -> Vec<FormAgent> {
    app.scheduled
        .form
        .as_ref()
        .map(|f| f.choices.agents.clone())
        .unwrap_or_default()
}

fn new_task(app: &mut LiveApp) {
    intents::frame(app, FrameIntent::OpenDestination(ID.to_owned()));
    intent(app, ScheduledIntent::NewTask);
}

#[test]
fn the_form_offers_the_primary_agents_held() {
    let mut app = signed_in();
    hold(&mut app);
    new_task(&mut app);
    let build = FormAgent {
        id: "build".to_owned(),
        name: "build".to_owned(),
    };
    assert_eq!(form_agents(&app), vec![build]);
}

#[test]
fn agents_read_while_the_form_is_open_and_the_polled_time_reach_it() {
    let mut app = signed_in();
    new_task(&mut app);
    assert_eq!(form_agents(&app), Vec::<FormAgent>::new());
    hold(&mut app);
    let now = Utc.timestamp_millis_opt(1_767_225_600_000).single();
    let Some(now) = now else {
        panic!("a fixed instant");
    };
    follow_form(&mut app, now);
    assert_eq!(form_agents(&app).len(), 1);
    assert_eq!(app.scheduled.form.as_ref().map(|f| f.now), Some(now));
}
