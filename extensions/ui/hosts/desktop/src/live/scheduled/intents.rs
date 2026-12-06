//! How a press reaches Scheduled on the desktop: the destination opened,
//! an intent handed to the section, and the two things the section's port
//! asks that the routines store does not do by itself (an edit sent, a run
//! begun here or on the farm).

use serde_json::{Map, Value};
use systemprompt_device_members::routines::farm::FarmLaunch;
use systemprompt_routines::model::{DeviceId, RoutineId};
use systemprompt_routines::store::{DeviceOwner, LocalEdit};
use systemprompt_ui_sections::scheduled::{
    ScheduledAsked, ScheduledProblem, Ticket, dispatch, enter,
};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::model::RoutinePlace;
use systemprompt_ui_views::scheduled::proposals::setup_prompt;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp, Page};
use super::ID;
use super::effect::ScheduledEffect;
use super::port::refuse;
use super::rows::{instructions_text, place};

// Why: the routine a launch belongs to, echoed back on the farm's task.
const ROUTINE_KEY: &str = "routineId";

pub(super) fn fresh_id() -> Option<RoutineId> {
    RoutineId::try_new(format!("rtn_{}", uuid::Uuid::new_v4().simple())).ok()
}

// Why: this device as a local routine's owner: its relay id and its name.
pub(super) fn here(accounts: &systemprompt_device::accounts::Accounts) -> Option<DeviceOwner> {
    let device = DeviceId::try_new(accounts.install_id().to_string()).ok()?;
    Some(DeviceOwner {
        device,
        name: accounts.device_name().to_owned(),
    })
}

pub(super) fn id_of(at: &RowRef) -> Option<RoutineId> {
    RoutineId::try_new(at.0.clone()).ok()
}

// Why: Scheduled takes the centre, read again each time it is opened.
pub fn open(app: &mut LiveApp) {
    app.page = Page::Destination(ID.to_owned());
    if app.scheduled_source.here.is_none() {
        app.scheduled_source.here =
            super::super::runner::link().and_then(|l| here(&l.services.accounts));
    }
    let locale = app.locale;
    enter(app, locale);
}

// Why: one edit on its way to the store, under the ticket its answer names.
pub(super) fn send(app: &mut LiveApp, ticket: Ticket, edit: LocalEdit) {
    app.push(Effect::Scheduled(ScheduledEffect::Edit {
        ticket,
        edit: Box::new(edit),
    }));
}

// Why: an edit the window makes outside the section (a proposal accepted),
// under a ticket of the section's so its answer reads the store again.
pub(super) fn send_edit(app: &mut LiveApp, edit: LocalEdit) -> Ticket {
    let ticket = app.scheduled.ticket();
    send(app, ticket, edit);
    ticket
}

// Why: a local routine's run is begun by the runner on this device; a cloud
// routine's is launched on the farm with its instructions and its model.
pub(super) fn run_now(app: &mut LiveApp, at: &RowRef) {
    let Some(stored) = app.scheduled_source.stored(at).cloned() else {
        return refuse(app, ScheduledAsked::Run(at.clone()), ScheduledProblem::Gone);
    };
    app.scheduled.launching = Some(at.clone());
    if place(&stored) == RoutinePlace::Local {
        app.push(Effect::Scheduled(ScheduledEffect::RunHere {
            id: stored.id,
        }));
        return;
    }
    let definition = &stored.definition;
    let mut origin = Map::new();
    origin.insert(ROUTINE_KEY.to_owned(), Value::from(stored.id.to_string()));
    let launch = FarmLaunch {
        prompt: Some(instructions_text(&definition.instructions)),
        model: definition.model.clone(),
        origin_context: Some(origin),
        ..FarmLaunch::default()
    };
    app.push(Effect::Scheduled(ScheduledEffect::Launch {
        id: stored.id,
        launch: Box::new(launch),
    }));
}

// Why: Create with chat opens a new chat and sends the setup prompt as the
// person's own message; the agent's proposal comes back as a card. With no
// folder chosen the send asks for one first and the prompt waits in the
// composer, as any first message does.
pub(crate) fn chat_setup(app: &mut LiveApp) {
    super::super::intents::frame(app, FrameIntent::NewSession);
    app.composer.draft = TextEdit::new(setup_prompt(app.locale));
    super::super::intents::composer(app, ComposerIntent::Send);
}

pub fn intent(app: &mut LiveApp, intent: ScheduledIntent) {
    super::super::intents::pressed("scheduled", &intent);
    if intent == ScheduledIntent::CreateWithChat {
        return chat_setup(app);
    }
    dispatch(app, intent);
}
