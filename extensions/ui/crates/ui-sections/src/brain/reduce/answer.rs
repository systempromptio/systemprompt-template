//! What the Brain does with what its host heard back: a read replaces what
//! was held, a change carried out is said and what stood for it is put
//! away, and a refusal is said where the person asked.

use super::close;
use crate::brain::port::{BrainAnswer, BrainAsked, BrainPort, Done};
use crate::brain::problem::BrainProblem;
use crate::brain::state::{BrainNotice, BrainState, Over, Write};

fn put_away(s: &mut BrainState, over: Over) {
    if s.over == Some(over) {
        s.over = None;
    }
}

fn done<P: BrainPort>(port: &mut P, done: Done) {
    let s = port.brain();
    match &done {
        Done::Acted(_) => s.acting = None,
        Done::Entered => {
            s.saving = None;
            put_away(s, Over::Enter);
        },
        Done::Edited => {
            s.saving = None;
            put_away(s, Over::Edit);
        },
        // Why: an erased fact leaves the list at once, before the next read.
        Done::Erased(id) => {
            s.saving = None;
            if let Some(read) = s.facts.as_mut() {
                read.rows.retain(|row| &row.id != id);
            }
        },
        Done::Decided(_) => s.deciding = None,
    }
    let erased = match &done {
        Done::Erased(id) => s.opened.as_ref().is_some_and(|open| &open.id == id),
        _ => false,
    };
    s.notice = Some(BrainNotice::Done(done));
    // Why: an erased fact has no page left to show.
    if erased {
        close(port);
    }
}

// Why: a failed read keeps what was read, with why the newer one failed; a
// refused change is said and what it was sent from stays, to be sent again.
fn refused(s: &mut BrainState, asked: BrainAsked, problem: BrainProblem) {
    let say = Some(BrainNotice::Refused(problem));
    match asked {
        BrainAsked::Read => s.failed = Some(problem),
        BrainAsked::More => {
            s.reading_more = false;
            s.notice = say;
        },
        BrainAsked::Proposals => s.proposals_failed = Some(problem),
        BrainAsked::Fact => {
            if let Some(open) = s.opened.as_mut() {
                open.failed = Some(problem);
            }
        },
        BrainAsked::Act(_) => {
            s.acting = None;
            s.notice = say;
        },
        BrainAsked::Enter | BrainAsked::Edit | BrainAsked::Erase => {
            let sent = match asked {
                BrainAsked::Enter => Write::Enter,
                BrainAsked::Edit => Write::Edit,
                _ => Write::Erase,
            };
            if s.saving == Some(sent) {
                s.saving = None;
            }
            s.notice = say;
        },
        BrainAsked::Decide => {
            s.deciding = None;
            s.notice = say;
        },
    }
}

pub fn answer<P: BrainPort>(port: &mut P, answer: BrainAnswer) {
    match answer {
        BrainAnswer::Facts(read) => {
            let s = port.brain();
            s.failed = None;
            s.reading_more = false;
            s.facts = Some(*read);
        },
        BrainAnswer::Proposals(rows) => {
            let s = port.brain();
            s.proposals_failed = None;
            s.proposals = Some(rows);
        },
        BrainAnswer::Fact(read) => {
            // Why: an answer for a fact that is not the open one is dropped.
            let open = port.brain().opened.as_mut();
            if let Some(open) = open.filter(|open| open.id == read.row.id) {
                open.failed = None;
                open.row = Some(read.row);
                open.timeline = Some(read.timeline);
            }
        },
        BrainAnswer::Done(change) => done(port, change),
        BrainAnswer::Refused { asked, problem } => refused(port.brain(), asked, problem),
    }
}
