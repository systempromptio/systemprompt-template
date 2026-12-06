//! How Scheduled moves: an intent from a view, an answer from the host.
//! Nothing here reads a clock, a store or the network; every effect is a
//! request handed to the port.

mod answers;
mod edits;
mod panes;

use super::intent::ScheduledIntent;
use super::list::visible;
use super::model::{DeleteAsk, RoutineSort};
use super::port::{ScheduledPort, ScheduledRequest};
use super::problem::{
    ScheduledCapability, ScheduledNotice, ScheduledNoticeTitle, ScheduledProblem,
};
use super::state::{ScheduledPage, ScheduledState};
use crate::row::RowRef;
use systemprompt_ui_components::locale::Locale;

pub use answers::answer;

// Why: the list read again, and the watch started unless one is waiting.
fn read<P: ScheduledPort>(port: &mut P) {
    port.request(ScheduledRequest::Read);
    if !port.scheduled().watching {
        port.scheduled().watching = true;
        port.request(ScheduledRequest::Watch);
    }
}

// Why: Scheduled came on screen: it speaks the app's language and is read
// again each time.
pub fn enter<P: ScheduledPort>(port: &mut P, locale: Locale) {
    let s = port.scheduled();
    s.locale = locale;
    s.credentials.locale = locale;
    read(port);
}

// Why: Scheduled opened from its root (a phone's drawer names the list, not
// the page last left): nothing stands over the list, and it is read again.
pub fn enter_at_list<P: ScheduledPort>(port: &mut P, locale: Locale) {
    let s = port.scheduled();
    s.page = ScheduledPage::List;
    s.form = None;
    s.editing = None;
    s.menu = None;
    s.confirm = None;
    enter(port, locale);
}

fn sort(s: &mut ScheduledState, by: RoutineSort) {
    if s.order.by == by {
        s.order.descending = !s.order.descending;
    } else {
        s.order.by = by;
        s.order.descending = false;
    }
}

fn select_all(s: &mut ScheduledState) {
    let list = s.list();
    s.selected = visible(&list).into_iter().map(|r| r.id.clone()).collect();
}

fn toggle_select(s: &mut ScheduledState, at: RowRef) {
    if let Some(i) = s.selected.iter().position(|r| *r == at) {
        s.selected.remove(i);
    } else {
        s.selected.push(at);
    }
}

fn retry<P: ScheduledPort>(port: &mut P) {
    port.scheduled().failed = None;
    port.request(ScheduledRequest::Sync);
    read(port);
}

fn open<P: ScheduledPort>(port: &mut P, at: RowRef) {
    let s = port.scheduled();
    s.facts = None;
    s.page = ScheduledPage::Detail(at.clone());
    port.request(ScheduledRequest::Detail(at));
}

fn row_intent<P: ScheduledPort>(port: &mut P, intent: ScheduledIntent) {
    port.scheduled().menu = None;
    match intent {
        ScheduledIntent::RunNow(at) => edits::run_now(port, at),
        ScheduledIntent::Pause(at) => edits::set_enabled(port, at, false),
        ScheduledIntent::Resume(at) => edits::set_enabled(port, at, true),
        ScheduledIntent::ToggleEnabled(at) => {
            let on = !edits::is_active(port.scheduled(), &at);
            edits::set_enabled(port, at, on);
        },
        ScheduledIntent::Duplicate(at) => edits::duplicate(port, at),
        ScheduledIntent::AskDelete(at) => port.scheduled().confirm = Some(DeleteAsk::One(at)),
        ScheduledIntent::Edit(at) => port.request(ScheduledRequest::Compose(Some(at))),
        ScheduledIntent::Open(at) => open(port, at),
        ScheduledIntent::AllRuns(at) => port.request(ScheduledRequest::ShowRuns(at)),
        ScheduledIntent::MoveHere(at) => edits::move_here(port, at),
        _ => {},
    }
}

fn list_intent(s: &mut ScheduledState, intent: ScheduledIntent) {
    match intent {
        ScheduledIntent::ShowTab(tab) => {
            s.tab = tab;
            s.selected.clear();
        },
        ScheduledIntent::PickStates(pick) => s.states = pick,
        ScheduledIntent::PickOwners(pick) => s.owners = pick,
        ScheduledIntent::Search => s.query = s.search.text.clone(),
        ScheduledIntent::ClearSearch => {
            s.search.clear();
            s.query.clear();
        },
        ScheduledIntent::SortBy(by) => sort(s, by),
        ScheduledIntent::ToggleMenu(at) => {
            let open = s.menu.as_ref() != Some(&at);
            s.menu = open.then_some(at);
        },
        ScheduledIntent::CloseMenu => s.menu = None,
        ScheduledIntent::CancelDelete => s.confirm = None,
        ScheduledIntent::ToggleSelect(at) => toggle_select(s, at),
        ScheduledIntent::SelectAll => select_all(s),
        ScheduledIntent::ClearSelection => s.selected.clear(),
        ScheduledIntent::AskDeleteSelected => s.confirm = Some(DeleteAsk::Selected),
        ScheduledIntent::Back => panes::back(s),
        _ => {},
    }
}

// Why: one intent carried out: the section moves, and what it asks goes to
// the host. A notice left by the last change is gone once the person acts.
pub fn dispatch<P: ScheduledPort>(port: &mut P, intent: ScheduledIntent) {
    port.scheduled().notice = None;
    match intent {
        ScheduledIntent::NewTask => port.request(ScheduledRequest::Compose(None)),
        // Why: a host that opens a chat takes this press before the section;
        // one that reaches here cannot, and says so.
        ScheduledIntent::CreateWithChat => {
            port.scheduled().notice = Some(ScheduledNotice {
                title: ScheduledNoticeTitle::NotOpened,
                problem: ScheduledProblem::Withheld {
                    capability: ScheduledCapability::Chat,
                },
            });
        },
        ScheduledIntent::Retry => retry(port),
        ScheduledIntent::ConfirmDelete => edits::confirm_delete(port),
        ScheduledIntent::PauseSelected => edits::bulk(port, false),
        ScheduledIntent::ResumeSelected => edits::bulk(port, true),
        ScheduledIntent::OpenRun(at) => port.request(ScheduledRequest::OpenRun(at)),
        ScheduledIntent::RunNow(_)
        | ScheduledIntent::Pause(_)
        | ScheduledIntent::Resume(_)
        | ScheduledIntent::ToggleEnabled(_)
        | ScheduledIntent::Duplicate(_)
        | ScheduledIntent::AskDelete(_)
        | ScheduledIntent::Edit(_)
        | ScheduledIntent::Open(_)
        | ScheduledIntent::AllRuns(_)
        | ScheduledIntent::MoveHere(_) => row_intent(port, intent),
        other => list_intent(port.scheduled(), other),
    }
}
