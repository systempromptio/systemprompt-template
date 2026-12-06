//! How Governance moves: an intent from a view, an answer from the host.
//! Nothing here reads a clock, a settings file or the network; every effect
//! is a request handed to the port.

use systemprompt_ui_components::locale::Locale;

use super::intent::GovernanceIntent;
use super::port::{GovernanceAnswer, GovernanceAsked, GovernancePort, GovernanceRequest};
use super::problem::GovernanceProblem;
use super::state::GovernanceState;
use crate::row::RowRef;

fn reread<P: GovernancePort>(port: &mut P) {
    let s = port.governance();
    s.failed = None;
    s.notice = None;
    port.request(GovernanceRequest::Read);
}

// Why: Governance came on screen from its root: it speaks the app's
// language, nothing stands over the list, and it is read again.
pub fn enter<P: GovernancePort>(port: &mut P, locale: Locale) {
    let s = port.governance();
    s.locale = locale;
    s.opened = None;
    s.choosing_filter = false;
    reread(port);
}

// Why: a decision opens only while the read lists it, so its page is never
// drawn from nothing.
fn open<P: GovernancePort>(port: &mut P, at: RowRef) {
    let s = port.governance();
    if s.decision(&at).is_none() {
        return;
    }
    s.opened = Some(at.clone());
    port.request(GovernanceRequest::Open(at));
}

fn close<P: GovernancePort>(port: &mut P) {
    if port.governance().opened.take().is_some() {
        port.request(GovernanceRequest::Close);
    }
}

// Why: older decisions are asked for once, while some remain.
fn more<P: GovernancePort>(port: &mut P) {
    let s = port.governance();
    if s.reading_older || !s.more() {
        return;
    }
    s.reading_older = true;
    port.request(GovernanceRequest::Older);
}

pub fn dispatch<P: GovernancePort>(port: &mut P, intent: GovernanceIntent) {
    port.governance().notice = None;
    match intent {
        GovernanceIntent::Refresh => reread(port),
        GovernanceIntent::Open(at) => open(port, at),
        GovernanceIntent::Close => close(port),
        GovernanceIntent::Search => {
            let s = port.governance();
            s.query = s.search.text.trim().to_owned();
        },
        GovernanceIntent::ClearSearch => {
            let s = port.governance();
            s.search.clear();
            s.query.clear();
        },
        GovernanceIntent::Show(filter) => {
            let s = port.governance();
            s.filter = filter;
            s.choosing_filter = false;
        },
        GovernanceIntent::ChooseFilter => port.governance().choosing_filter = true,
        GovernanceIntent::CloseFilter => port.governance().choosing_filter = false,
        GovernanceIntent::More => more(port),
        GovernanceIntent::OpenRule(at) => port.request(GovernanceRequest::Rules(Some(at))),
        GovernanceIntent::OpenRules => port.request(GovernanceRequest::Rules(None)),
        GovernanceIntent::AskAccess(at) => port.request(GovernanceRequest::AskAccess(at)),
    }
}

// Why: a failed read keeps what was read, with why the newer one failed; a
// refused press is said and changes nothing.
fn refused(s: &mut GovernanceState, asked: GovernanceAsked, problem: GovernanceProblem) {
    match asked {
        GovernanceAsked::Read => s.failed = Some(problem),
        GovernanceAsked::Older => {
            s.reading_older = false;
            s.notice = Some(problem);
        },
        GovernanceAsked::Rules | GovernanceAsked::Access => s.notice = Some(problem),
    }
}

pub fn answer<P: GovernancePort>(port: &mut P, answer: GovernanceAnswer) {
    match answer {
        GovernanceAnswer::Read(read) => {
            let s = port.governance();
            s.failed = None;
            s.reading_older = false;
            s.read = Some(*read);
            // Why: a decision missing from the read has no page to show.
            let gone = s.opened.as_ref().is_some_and(|at| s.decision(at).is_none());
            if gone {
                close(port);
            }
        },
        GovernanceAnswer::Rescoped => {
            let s = port.governance();
            s.read = None;
            s.failed = None;
            s.reading_older = false;
        },
        GovernanceAnswer::Refused { asked, problem } => refused(port.governance(), asked, problem),
    }
}
