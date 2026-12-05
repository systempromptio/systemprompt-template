//! The routine form as the phone opens it: on a new schedule, on one the client
//! has read in full for an edit, or on a copy of one.
//!
//! The agents are the instance's (one is needed), the zone is the instance's,
//! and every schedule of the phone's runs there.

use systemprompt_models::sessions::ScheduleDetail;
use systemprompt_ui_sections::conversation::naming::agent_display;
use systemprompt_ui_sections::scheduled::form::{
    FormAgent, FormChoices, FormLocation, FormMode, RoutineForm,
};
use systemprompt_ui_sections::scheduled::{ScheduledAnswer, answer};

use super::super::{Intent, PhoneState};
use crate::bind::scheduled as read;
use crate::live::scheduled::{Awaited, Purpose, ScheduleCall, ZONE, row_ref};
use crate::route::Screen;

pub(super) fn agents(s: &PhoneState) -> Vec<FormAgent> {
    s.agent_names()
        .into_iter()
        .map(|agent| FormAgent {
            id: agent.clone(),
            name: agent_display(&agent),
        })
        .collect()
}

fn choices(s: &PhoneState) -> FormChoices {
    FormChoices {
        agents: agents(s),
        agent_required: true,
        ..FormChoices::default()
    }
}

// Why: the form shown, the agents it offers read again as it opens.
fn show(s: &mut PhoneState, editing: Option<&ScheduleDetail>, mut form: RoutineForm) {
    form.chrome = s.scheduled.chrome;
    form.location = FormLocation::Cloud;
    form.opened = form.draft();
    s.send(Intent::Refresh(Screen::NewSchedule));
    answer(
        s,
        ScheduledAnswer::Compose {
            editing: editing.map(|detail| row_ref(&detail.summary.id)),
            form: Box::new(form),
        },
    );
}

// Why: a new schedule's form, with the first agent listed chosen.
pub(super) fn fresh(s: &mut PhoneState) {
    let spread = s.scheduled.rows.as_ref().map_or(0, Vec::len);
    let mut form = RoutineForm::create(choices(s), ZONE, s.now, spread);
    form.agent = s.agent_names().into_iter().next();
    show(s, None, form);
}

// Why: the form on a schedule the client read in full: its own for an
// edit; for a copy a new schedule's, under the copy's name and switched on,
// whose request is kept once the form stands.
fn on(s: &mut PhoneState, detail: &ScheduleDetail, purpose: &Purpose) {
    let mut draft = read::draft(detail);
    if let Purpose::Duplicate { name, .. } = purpose {
        draft.name.clone_from(name);
        draft.enabled = true;
    }
    let mut form = RoutineForm::edit(&draft, choices(s), ZONE, s.now);
    match purpose {
        Purpose::Edit => show(s, Some(detail), form),
        Purpose::Duplicate { ticket, .. } => {
            form.mode = FormMode::Create;
            show(s, None, form);
            answer(s, ScheduledAnswer::Kept(*ticket));
        },
    }
}

// Why: an open the client reports done with the schedule in its snapshot
// becomes the form, and the client lets the schedule go. False for any
// other call, and for an open that left nothing opened (its refusal is the
// caller's to answer).
pub(super) fn reopened(s: &mut PhoneState, awaited: &Awaited) -> bool {
    let Awaited::Open { id, purpose } = awaited else {
        return false;
    };
    let held = s.scheduled_source.snapshot.as_ref();
    let Some(detail) = held
        .and_then(|snapshot| snapshot.opened.clone())
        .filter(|detail| &detail.summary.id == id)
    else {
        return false;
    };
    on(s, &detail, purpose);
    s.send(Intent::Schedule(ScheduleCall::Close));
    true
}
