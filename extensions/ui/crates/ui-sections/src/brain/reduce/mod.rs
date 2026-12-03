//! How the Brain moves on a press. Nothing here reads a clock or the
//! network; every effect is a request handed to the port.

mod answer;

use systemprompt_ui_components::locale::Locale;

pub use answer::answer;

use super::draft::{DraftProblem, EnterDraft, field_lines, parse_fields};
use super::intent::BrainIntent;
use super::model::{FactAct, ProposalState, Verdict};
use super::port::{BrainPort, BrainRequest};
use super::state::{FactOpen, Over, Write};
use crate::row::RowRef;

fn reread<P: BrainPort>(port: &mut P) {
    let s = port.brain();
    s.failed = None;
    s.proposals_failed = None;
    port.request(BrainRequest::Read);
}

// Why: the Brain came on screen from its root: it speaks the app's language,
// nothing stands over the list, and it is read again.
pub fn enter<P: BrainPort>(port: &mut P, locale: Locale) {
    let s = port.brain();
    s.locale = locale;
    s.opened = None;
    s.over = None;
    s.notice = None;
    reread(port);
}

// Why: a fact opens only while the read lists it, so its page is never
// drawn from nothing.
fn open<P: BrainPort>(port: &mut P, at: RowRef) {
    let s = port.brain();
    if s.fact(&at).is_none() {
        return;
    }
    s.over = None;
    s.acting = None;
    s.opened = Some(FactOpen {
        id: at.clone(),
        row: None,
        timeline: None,
        failed: None,
    });
    port.request(BrainRequest::Open(at));
}

pub(super) fn close<P: BrainPort>(port: &mut P) {
    let s = port.brain();
    if s.opened.take().is_some() {
        s.over = None;
        s.acting = None;
        port.request(BrainRequest::Close);
    }
}

// Why: the filter changed, so the rows read under the old one are gone and
// the list loads until the host answers under the new one.
fn narrow<P: BrainPort>(port: &mut P) {
    let s = port.brain();
    s.facts = None;
    s.failed = None;
    s.reading_more = false;
    let filter = s.filter.clone();
    port.request(BrainRequest::Narrow(filter));
}

fn more<P: BrainPort>(port: &mut P) {
    let s = port.brain();
    if s.reading_more || !s.more() {
        return;
    }
    s.reading_more = true;
    port.request(BrainRequest::More);
}

fn send_act<P: BrainPort>(port: &mut P, act: FactAct, reason: String) {
    let s = port.brain();
    let Some(fact) = s.opened.as_ref().map(|open| open.id.clone()) else {
        return;
    };
    s.acting = Some(act);
    port.request(BrainRequest::Act { fact, act, reason });
}

// Why: one act at a time on the open fact, and only one the host offers.
fn act<P: BrainPort>(port: &mut P, act: FactAct) {
    let s = port.brain();
    let offered = s.open_row().is_some_and(|row| row.acts.contains(&act));
    if !offered || s.acting.is_some() {
        return;
    }
    if act.takes_reason() {
        s.reason.clear();
        s.draft_problem = None;
        s.over = Some(Over::Reason(act));
    } else {
        send_act(port, act, String::new());
    }
}

fn submit_reason<P: BrainPort>(port: &mut P) {
    let s = port.brain();
    let Some(Over::Reason(act)) = s.over else {
        return;
    };
    let reason = s.reason.text.trim().to_owned();
    if act.needs_reason() && reason.is_empty() {
        s.draft_problem = Some(DraftProblem::Reason);
        return;
    }
    s.over = None;
    s.draft_problem = None;
    send_act(port, act, reason);
}

fn submit_fact<P: BrainPort>(port: &mut P) {
    let s = port.brain();
    if s.over != Some(Over::Enter) || s.saving.is_some() {
        return;
    }
    match EnterDraft::parse(&s.kind.text, &s.subject.text, &s.fields.text) {
        Ok(draft) => {
            s.draft_problem = None;
            s.saving = Some(Write::Enter);
            port.request(BrainRequest::Enter(draft));
        },
        Err(problem) => s.draft_problem = Some(problem),
    }
}

fn edit_fields<P: BrainPort>(port: &mut P) {
    let s = port.brain();
    let Some(lines) = s.open_row().map(|row| field_lines(&row.fields)) else {
        return;
    };
    s.edit.clear();
    s.edit.text = lines;
    s.draft_problem = None;
    s.over = Some(Over::Edit);
}

fn save_fields<P: BrainPort>(port: &mut P) {
    let s = port.brain();
    let Some(fact) = s.opened.as_ref().map(|open| open.id.clone()) else {
        return;
    };
    if s.over != Some(Over::Edit) || s.saving.is_some() {
        return;
    }
    match parse_fields(&s.edit.text) {
        Ok(fields) => {
            s.draft_problem = None;
            s.saving = Some(Write::Edit);
            port.request(BrainRequest::Edit { fact, fields });
        },
        Err(problem) => s.draft_problem = Some(problem),
    }
}

// Why: an erasure is sent only from the question that asks for it.
fn erase<P: BrainPort>(port: &mut P) {
    let s = port.brain();
    let Some(fact) = s.opened.as_ref().map(|open| open.id.clone()) else {
        return;
    };
    if s.over != Some(Over::Erase) || s.saving.is_some() {
        return;
    }
    s.over = None;
    s.saving = Some(Write::Erase);
    port.request(BrainRequest::Erase(fact));
}

// Why: one decision at a time, and only on a proposal still open.
fn decide<P: BrainPort>(port: &mut P, proposal: RowRef, verdict: Verdict) {
    let s = port.brain();
    let open = s
        .proposals_in(ProposalState::Open)
        .any(|row| row.id == proposal);
    if !open || s.deciding.is_some() {
        return;
    }
    s.deciding = Some((proposal.clone(), verdict));
    port.request(BrainRequest::Decide { proposal, verdict });
}

fn stand<P: BrainPort>(port: &mut P, over: Over) {
    let s = port.brain();
    let fact_open = s.opened.is_some();
    let allowed = match over {
        Over::Filter | Over::Enter => true,
        Over::Erase | Over::Edit | Over::Reason(_) => fact_open,
    };
    if !allowed {
        return;
    }
    if over == Over::Enter {
        s.kind.clear();
        s.subject.clear();
        s.fields.clear();
    }
    s.draft_problem = None;
    s.over = Some(over);
}

pub fn dispatch<P: BrainPort>(port: &mut P, intent: BrainIntent) {
    port.brain().notice = None;
    match intent {
        BrainIntent::Refresh => reread(port),
        BrainIntent::Tab(tab) => port.brain().tab = tab,
        BrainIntent::Open(at) => open(port, at),
        BrainIntent::Close => close(port),
        BrainIntent::Search => {
            let s = port.brain();
            s.query = s.search.text.trim().to_owned();
        },
        BrainIntent::ClearSearch => {
            let s = port.brain();
            s.search.clear();
            s.query.clear();
        },
        BrainIntent::ChooseFilter => stand(port, Over::Filter),
        BrainIntent::ToggleStatus(status) => {
            port.brain().filter.toggle(status);
            narrow(port);
        },
        BrainIntent::ClearFilter => {
            let s = port.brain();
            if !s.filter.is_empty() {
                s.filter = super::model::FactFilter::default();
                narrow(port);
            }
        },
        BrainIntent::More => more(port),
        BrainIntent::Act(wanted) => act(port, wanted),
        BrainIntent::SubmitReason => submit_reason(port),
        BrainIntent::AddFact => stand(port, Over::Enter),
        BrainIntent::SubmitFact => submit_fact(port),
        BrainIntent::EditFields => edit_fields(port),
        BrainIntent::SaveFields => save_fields(port),
        BrainIntent::AskErase => stand(port, Over::Erase),
        BrainIntent::Erase => erase(port),
        BrainIntent::Dismiss => {
            let s = port.brain();
            s.over = None;
            s.draft_problem = None;
        },
        BrainIntent::Approve(at) => decide(port, at, Verdict::Approve),
        BrainIntent::Reject(at) => decide(port, at, Verdict::Reject),
    }
}
