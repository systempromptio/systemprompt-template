// The schedules scenes: two schedules, one paused, and the create form
// half filled.

use chrono::TimeDelta;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::{ListPhase, ScheduleRow};
use systemprompt_ui_phone::{PhoneState, Screen};

use super::home;
use crate::support::now;

pub fn schedules() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Schedules);
    state.schedules.phase = ListPhase::Content;
    state.schedules.rows = vec![
        ScheduleRow {
            id: "s1".to_owned(),
            name: "Morning triage".to_owned(),
            agent: "builder".to_owned(),
            cadence: "Weekdays at 09:00 UTC".to_owned(),
            next_at: Some(now() + TimeDelta::hours(3)),
            paused: None,
            changing: false,
        },
        ScheduleRow {
            id: "s2".to_owned(),
            name: "Weekly report".to_owned(),
            agent: "writer".to_owned(),
            cadence: "Every Monday at 09:00 UTC".to_owned(),
            next_at: None,
            paused: Some("Paused".to_owned()),
            changing: false,
        },
    ];
    state
}

pub fn schedule_form() -> PhoneState {
    let mut state = schedules();
    state.schedule_form.open = true;
    state.schedule_form.name = TextEdit::new("Nightly build check");
    state
}
