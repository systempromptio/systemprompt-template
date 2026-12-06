//! How Scheduled takes in what its host heard back: a read, the watch's
//! tick, a change kept or refused (put back, with its failure named), a sync
//! pass, a run started and the credentials.

use super::super::model::RoutineRow;
use super::super::port::{ScheduledAnswer, ScheduledAsked, ScheduledPort, ScheduledRequest};
use super::super::problem::{ScheduledNotice, ScheduledNoticeTitle, ScheduledProblem};
use super::super::state::{ScheduledPage, ScheduledState, Ticket};
use super::{panes, read};
use crate::row::RowRef;

const fn notify(s: &mut ScheduledState, title: ScheduledNoticeTitle, problem: ScheduledProblem) {
    s.notice = Some(ScheduledNotice { title, problem });
}

// Why: a read shows every change the host has kept, so those stop being
// drawn ahead; a routine that is gone leaves the selection and its page.
fn rows<P: ScheduledPort>(port: &mut P, rows: Vec<RoutineRow>) {
    let s = port.scheduled();
    s.optimism.retain(|o| !o.settled);
    s.rows = Some(rows);
    let shown = s.shown();
    s.selected.retain(|at| shown.iter().any(|r| &r.id == at));
    let ScheduledPage::Detail(at) = &s.page else {
        return;
    };
    if s.row(at).is_some() {
        let at = at.clone();
        port.request(ScheduledRequest::Detail(at));
    } else {
        s.page = ScheduledPage::List;
    }
}

fn kept<P: ScheduledPort>(port: &mut P, ticket: Ticket) {
    for o in port
        .scheduled()
        .optimism
        .iter_mut()
        .filter(|o| o.ticket == ticket)
    {
        o.settled = true;
    }
    port.request(ScheduledRequest::Read);
}

// Why: the host's answer to the form's save: kept, the routine's page.
fn saved<P: ScheduledPort>(port: &mut P, ticket: Ticket, id: RowRef) {
    let s = port.scheduled();
    if s.saving != Some(ticket) {
        return kept(port, ticket);
    }
    s.saving = None;
    s.form = None;
    s.editing = None;
    s.facts = None;
    s.page = ScheduledPage::Detail(id);
    port.request(ScheduledRequest::Read);
}

// Why: a change the host refused: the form stays with the failure named,
// or the row goes back to what the host holds and a notice says why.
fn edit_refused<P: ScheduledPort>(port: &mut P, ticket: Ticket, problem: ScheduledProblem) {
    let s = port.scheduled();
    if s.saving == Some(ticket) {
        s.saving = None;
        let cause = problem.text(s.locale);
        if let Some(form) = s.form.as_mut() {
            form.finish_save(Some(cause));
        }
    } else {
        s.optimism.retain(|o| o.ticket != ticket);
        notify(s, ScheduledNoticeTitle::NotChanged, problem);
    }
    port.request(ScheduledRequest::Read);
}

fn refused<P: ScheduledPort>(port: &mut P, asked: &ScheduledAsked, problem: ScheduledProblem) {
    let s = port.scheduled();
    match asked {
        ScheduledAsked::Read => s.failed = Some(problem),
        ScheduledAsked::Sync => {
            s.failed = Some(problem);
            port.request(ScheduledRequest::Read);
        },
        ScheduledAsked::Detail => s.facts = None,
        ScheduledAsked::Compose => notify(s, ScheduledNoticeTitle::NotChanged, problem),
        ScheduledAsked::Edit(ticket) => edit_refused(port, *ticket, problem),
        ScheduledAsked::Run(_) => {
            s.launching = None;
            notify(s, ScheduledNoticeTitle::NotRun, problem);
        },
        ScheduledAsked::Runs => notify(s, ScheduledNoticeTitle::NotOpened, problem),
        ScheduledAsked::Credentials => panes::credentials_refused(s, problem),
        ScheduledAsked::SaveCredential => {
            let cause = problem.text(s.locale);
            s.credentials.finish_save(Some(cause));
        },
        ScheduledAsked::Revoke => {
            notify(s, ScheduledNoticeTitle::CredentialNotChanged, problem);
            port.request(ScheduledRequest::Credentials);
        },
        ScheduledAsked::Grant => notify(s, ScheduledNoticeTitle::CredentialNotChanged, problem),
    }
}

// Why: one answer taken in: the section moves, and what follows from it
// (the next read, the credentials listed again) goes to the host.
pub fn answer<P: ScheduledPort>(port: &mut P, answer: ScheduledAnswer) {
    match answer {
        ScheduledAnswer::Rows(read) => rows(port, read),
        ScheduledAnswer::Ticked { shown } => {
            port.scheduled().watching = false;
            if shown {
                read(port);
            }
        },
        ScheduledAnswer::Synced { offline } => {
            let s = port.scheduled();
            s.offline = offline;
            s.failed = None;
            port.request(ScheduledRequest::Read);
        },
        ScheduledAnswer::Detail(facts) => port.scheduled().facts = Some(*facts),
        ScheduledAnswer::Compose { editing, form } => panes::compose(port, editing, *form),
        ScheduledAnswer::Kept(ticket) => kept(port, ticket),
        ScheduledAnswer::Saved { ticket, id } => saved(port, ticket, id),
        ScheduledAnswer::Launched(_) => {
            port.scheduled().launching = None;
            port.request(ScheduledRequest::Read);
        },
        ScheduledAnswer::Credentials(held) => panes::listed(port.scheduled(), held),
        ScheduledAnswer::CredentialSaved => {
            port.scheduled().credentials.finish_save(None);
            port.request(ScheduledRequest::Credentials);
        },
        ScheduledAnswer::Revoked => port.request(ScheduledRequest::Credentials),
        ScheduledAnswer::Refused { asked, problem } => refused(port, &asked, problem),
    }
}
