//! The Scheduled list's and detail's presses: the page opened, the filters,
//! search and sort applied, and each change to a routine sent to the store
//! with the row drawn as it will be until the store answers.

use serde_json::{Map, Value};
use systemprompt_routines::farm::FarmLaunch;
use systemprompt_routines::model::{DeviceId, RoutineId};
use systemprompt_routines::store::{DeviceOwner, LocalEdit};
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::list::visible;
use systemprompt_ui_views::scheduled::model::{DeleteAsk, RoutinePlace, RoutineSort, RoutineState};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp, Page};
use super::effect::{ScheduledEffect, ScheduledProblem};
use super::rows::{instructions_text, place};
use super::runs::RunsRoutine;
use super::words::ScheduledHostWords as W;
use super::{ID, ScheduledOptimism, ScheduledPage, ScheduledPending, forms};

// Why: the routine a launch belongs to, echoed back on the farm's task.
const ROUTINE_KEY: &str = "routineId";

pub(super) fn fresh_id() -> Option<RoutineId> {
    RoutineId::try_new(format!("rtn_{}", uuid::Uuid::new_v4().simple())).ok()
}

// Why: this device as a local routine's owner: its relay id and its name.
pub(super) fn here(accounts: &systemprompt_device::accounts::Accounts) -> Option<DeviceOwner> {
    let device = DeviceId::try_new(accounts.install_id().into_inner()).ok()?;
    Some(DeviceOwner {
        device,
        name: accounts.device_name().to_owned(),
    })
}

pub(super) fn id_of(at: &RowRef) -> Option<RoutineId> {
    RoutineId::try_new(at.0.clone()).ok()
}

pub(super) fn read(app: &mut LiveApp) {
    app.push(Effect::Scheduled(ScheduledEffect::Read));
    if !app.scheduled.watching {
        app.scheduled.watching = true;
        app.push(Effect::Scheduled(ScheduledEffect::Watch));
    }
}

// Why: Scheduled takes the centre, read again each time it is opened.
pub fn open(app: &mut LiveApp) {
    app.page = Page::Destination(ID.to_owned());
    if app.scheduled.here.is_none() {
        app.scheduled.here = super::super::runner::link().and_then(|l| here(&l.services.accounts));
    }
    app.scheduled.locale = app.locale;
    app.scheduled.credentials.locale = app.locale;
    read(app);
}

// Why: a change to one routine, sent to the store and drawn at once when it
// shows on the row.
pub(super) fn send_edit(
    app: &mut LiveApp,
    edit: LocalEdit,
    pending: Option<(RoutineId, ScheduledPending)>,
) -> u64 {
    let ticket = app.scheduled.ticket();
    if let Some((id, pending)) = pending {
        app.scheduled.optimism.push(ScheduledOptimism {
            ticket,
            id,
            pending,
            settled: false,
        });
    }
    app.push(Effect::Scheduled(ScheduledEffect::Edit {
        ticket,
        edit: Box::new(edit),
    }));
    ticket
}

fn set_enabled(app: &mut LiveApp, at: &RowRef, on: bool) {
    let Some(id) = id_of(at) else {
        return;
    };
    let edit = if on {
        LocalEdit::Resume { id: id.clone() }
    } else {
        LocalEdit::Pause { id: id.clone() }
    };
    send_edit(app, edit, Some((id, ScheduledPending::Enabled(on))));
}

fn remove(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = id_of(at) else {
        return;
    };
    app.scheduled.selected.retain(|r| r != at);
    send_edit(
        app,
        LocalEdit::Remove { id: id.clone() },
        Some((id, ScheduledPending::Removed)),
    );
}

fn duplicate(app: &mut LiveApp, at: &RowRef) {
    let (Some(from), Some(id)) = (id_of(at), fresh_id()) else {
        return;
    };
    let Some(name) = app.scheduled.stored(at).map(|s| s.definition.name.clone()) else {
        return;
    };
    let name = W::Copy.say(app.locale, &[("name", &name)]);
    send_edit(app, LocalEdit::Duplicate { from, id, name }, None);
}

fn move_here(app: &mut LiveApp, at: &RowRef) {
    let (Some(id), Some(owner)) = (id_of(at), app.scheduled.here.clone()) else {
        forms::toast(app, W::NotChanged, ScheduledProblem::Detached);
        return;
    };
    send_edit(app, LocalEdit::MoveHere { id, owner }, None);
}

pub(super) fn run_now(app: &mut LiveApp, at: &RowRef) {
    let Some(stored) = app.scheduled.stored(at).cloned() else {
        return;
    };
    if place(&stored) == RoutinePlace::Local {
        app.scheduled.launching = Some(stored.id.clone());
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
    app.scheduled.launching = Some(stored.id.clone());
    app.push(Effect::Scheduled(ScheduledEffect::Launch {
        id: stored.id,
        launch: Box::new(launch),
    }));
}

fn is_active(app: &LiveApp, at: &RowRef) -> bool {
    app.scheduled
        .rows()
        .iter()
        .any(|r| &r.id == at && r.state == RoutineState::Active)
}

fn confirm_delete(app: &mut LiveApp) {
    match app.scheduled.confirm.take() {
        Some(DeleteAsk::One(at)) => {
            remove(app, &at);
            if app.scheduled.page == ScheduledPage::Detail(at) {
                app.scheduled.page = ScheduledPage::List;
            }
        },
        Some(DeleteAsk::Selected) => {
            for at in std::mem::take(&mut app.scheduled.selected) {
                remove(app, &at);
            }
        },
        None => {},
    }
}

fn bulk(app: &mut LiveApp, on: bool) {
    for at in std::mem::take(&mut app.scheduled.selected) {
        set_enabled(app, &at, on);
    }
}

fn sort(app: &mut LiveApp, by: RoutineSort) {
    let order = &mut app.scheduled.order;
    if order.by == by {
        order.descending = !order.descending;
    } else {
        order.by = by;
        order.descending = false;
    }
}

fn select_all(app: &mut LiveApp) {
    let list = app.scheduled.list();
    app.scheduled.selected = visible(&list).into_iter().map(|r| r.id.clone()).collect();
}

fn toggle_select(app: &mut LiveApp, at: RowRef) {
    let selected = &mut app.scheduled.selected;
    if let Some(i) = selected.iter().position(|r| *r == at) {
        selected.remove(i);
    } else {
        selected.push(at);
    }
}

fn retry(app: &mut LiveApp) {
    app.scheduled.failed = None;
    app.push(Effect::Scheduled(ScheduledEffect::Sync));
    read(app);
}

fn row_intent(app: &mut LiveApp, intent: ScheduledIntent) {
    app.scheduled.menu = None;
    match intent {
        ScheduledIntent::RunNow(at) => run_now(app, &at),
        ScheduledIntent::Pause(at) => set_enabled(app, &at, false),
        ScheduledIntent::Resume(at) => set_enabled(app, &at, true),
        ScheduledIntent::ToggleEnabled(at) => {
            let on = !is_active(app, &at);
            set_enabled(app, &at, on);
        },
        ScheduledIntent::Duplicate(at) => duplicate(app, &at),
        ScheduledIntent::AskDelete(at) => app.scheduled.confirm = Some(DeleteAsk::One(at)),
        ScheduledIntent::Edit(at) => forms::open_edit(app, &at),
        ScheduledIntent::Open(at) => app.scheduled.page = ScheduledPage::Detail(at),
        ScheduledIntent::AllRuns(at) => {
            let routine = id_of(&at).map(|id| RunsRoutine::of(app.scheduled.store.as_ref(), id));
            super::desks::show_runs(app, routine);
        },
        ScheduledIntent::MoveHere(at) => move_here(app, &at),
        _ => {},
    }
}

pub fn intent(app: &mut LiveApp, intent: ScheduledIntent) {
    super::super::intents::pressed("scheduled", &intent);
    match intent {
        ScheduledIntent::ShowTab(tab) => {
            app.scheduled.tab = tab;
            app.scheduled.selected.clear();
        },
        ScheduledIntent::PickStates(pick) => app.scheduled.states = pick,
        ScheduledIntent::PickOwners(pick) => app.scheduled.owners = pick,
        ScheduledIntent::Search => app.scheduled.query = app.scheduled.search.text.clone(),
        ScheduledIntent::ClearSearch => {
            app.scheduled.search.clear();
            app.scheduled.query.clear();
        },
        ScheduledIntent::SortBy(by) => sort(app, by),
        ScheduledIntent::NewTask => forms::open_create(app),
        ScheduledIntent::Retry => retry(app),
        ScheduledIntent::ToggleMenu(at) => {
            let open = app.scheduled.menu.as_ref() != Some(&at);
            app.scheduled.menu = open.then_some(at);
        },
        ScheduledIntent::CloseMenu => app.scheduled.menu = None,
        ScheduledIntent::ConfirmDelete => confirm_delete(app),
        ScheduledIntent::CancelDelete => app.scheduled.confirm = None,
        ScheduledIntent::ToggleSelect(at) => toggle_select(app, at),
        ScheduledIntent::SelectAll => select_all(app),
        ScheduledIntent::ClearSelection => app.scheduled.selected.clear(),
        ScheduledIntent::PauseSelected => bulk(app, false),
        ScheduledIntent::ResumeSelected => bulk(app, true),
        ScheduledIntent::AskDeleteSelected => app.scheduled.confirm = Some(DeleteAsk::Selected),
        ScheduledIntent::Back => forms::back(app),
        ScheduledIntent::OpenRun(at) => super::desks::open_run(app, &at),
        other => row_intent(app, other),
    }
}
