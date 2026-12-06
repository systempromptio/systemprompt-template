//! Each change to a routine: sent to the host with a ticket, and drawn at
//! once when it shows on the row, until the host's answer keeps it or puts
//! it back.

use systemprompt_ui_components::locale::Catalogue;

use super::super::model::{DeleteAsk, RoutineState};
use super::super::port::{ScheduledPort, ScheduledRequest};
use super::super::state::{ScheduledPage, ScheduledPending, ScheduledState, Ticket};
use super::super::words::ScheduledSay;
use crate::row::RowRef;
use crate::ticket::Optimism;

// Why: one change on its way: a ticket for its answer, and the row drawn as
// it will be when the change shows on it.
pub(super) fn send<P: ScheduledPort>(
    port: &mut P,
    pending: Option<(RowRef, ScheduledPending)>,
    request: impl FnOnce(Ticket) -> ScheduledRequest,
) -> Ticket {
    let s = port.scheduled();
    let ticket = s.ticket();
    if let Some((id, pending)) = pending {
        s.optimism.push(Optimism {
            ticket,
            id,
            pending,
            settled: false,
        });
    }
    port.request(request(ticket));
    ticket
}

pub(super) fn set_enabled<P: ScheduledPort>(port: &mut P, id: RowRef, on: bool) {
    send(
        port,
        Some((id.clone(), ScheduledPending::Enabled(on))),
        |ticket| ScheduledRequest::SetEnabled { ticket, id, on },
    );
}

fn remove<P: ScheduledPort>(port: &mut P, id: RowRef) {
    port.scheduled().selected.retain(|r| r != &id);
    send(
        port,
        Some((id.clone(), ScheduledPending::Removed)),
        |ticket| ScheduledRequest::Delete { ticket, id },
    );
}

pub(super) fn duplicate<P: ScheduledPort>(port: &mut P, id: RowRef) {
    let s = port.scheduled();
    let Some(name) = s.row(&id).map(|row| row.name.clone()) else {
        return;
    };
    let name = ScheduledSay::Copy.say(s.locale, &[("name", &name)]);
    send(port, None, |ticket| ScheduledRequest::Duplicate {
        ticket,
        id,
        name,
    });
}

pub(super) fn move_here<P: ScheduledPort>(port: &mut P, id: RowRef) {
    send(port, None, |ticket| ScheduledRequest::MoveHere {
        ticket,
        id,
    });
}

pub(super) fn run_now<P: ScheduledPort>(port: &mut P, id: RowRef) {
    let s = port.scheduled();
    if s.row(&id).is_none() {
        return;
    }
    s.launching = Some(id.clone());
    port.request(ScheduledRequest::RunNow(id));
}

pub(super) fn is_active(s: &ScheduledState, at: &RowRef) -> bool {
    s.shown()
        .iter()
        .any(|r| &r.id == at && r.state == RoutineState::Active)
}

pub(super) fn confirm_delete<P: ScheduledPort>(port: &mut P) {
    match port.scheduled().confirm.take() {
        Some(DeleteAsk::One(at)) => {
            remove(port, at.clone());
            let s = port.scheduled();
            if s.page == ScheduledPage::Detail(at) {
                s.page = ScheduledPage::List;
            }
        },
        Some(DeleteAsk::Selected) => {
            for at in std::mem::take(&mut port.scheduled().selected) {
                remove(port, at);
            }
        },
        None => {},
    }
}

pub(super) fn bulk<P: ScheduledPort>(port: &mut P, on: bool) {
    for at in std::mem::take(&mut port.scheduled().selected) {
        set_enabled(port, at, on);
    }
}
