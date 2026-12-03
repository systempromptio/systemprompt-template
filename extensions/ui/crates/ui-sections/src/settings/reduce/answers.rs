//! How Settings takes in what its host heard back: a page's facts, a choice
//! kept or refused (put back, with its reason named), the instances, a
//! switch, a sign-out and a copy.

use super::super::port::{SettingsAnswer, SettingsAsked, SettingsPort};
use super::super::problem::{SettingsNotice, SettingsNoticeTitle, SettingsProblem};
use super::super::state::{ChoiceTicket, Held, SettingsState};
use super::{choices, close_sheet, enter};

fn settle(s: &mut SettingsState, ticket: ChoiceTicket) -> Option<super::super::intent::Change> {
    let at = s.pending.iter().position(|p| p.ticket == ticket)?;
    Some(s.pending.remove(at).undo)
}

const fn notice(s: &mut SettingsState, title: SettingsNoticeTitle, problem: SettingsProblem) {
    s.notice = Some(SettingsNotice { title, problem });
}

fn sheet_refused(s: &mut SettingsState, problem: SettingsProblem) {
    s.busy = false;
    s.switching = None;
    s.sheet_problem = Some(problem);
}

// Why: the refused value is dropped and what it replaced is back in place;
// an answer for a ticket already settled changes nothing.
fn unkept(s: &mut SettingsState, ticket: ChoiceTicket, problem: SettingsProblem) {
    let Some(undo) = settle(s, ticket) else {
        return;
    };
    // Why: discard-ok: the value handed back is the refused one.
    let _refused = choices::apply(s, undo);
    notice(s, SettingsNoticeTitle::Save, problem);
}

fn refused(s: &mut SettingsState, asked: SettingsAsked, problem: SettingsProblem) {
    match asked {
        SettingsAsked::Read(section) => s.refuse(section, problem),
        SettingsAsked::Instances
        | SettingsAsked::Discover
        | SettingsAsked::Switch
        | SettingsAsked::SignOut => {
            sheet_refused(s, problem);
        },
        SettingsAsked::Copy => notice(s, SettingsNoticeTitle::Copy, problem),
        SettingsAsked::AllowPush => notice(s, SettingsNoticeTitle::Allow, problem),
        SettingsAsked::NotificationSettings | SettingsAsked::Licences | SettingsAsked::Store => {
            notice(s, SettingsNoticeTitle::Open, problem);
        },
    }
}

// Why: one answer taken in. A switch to another instance makes every page's
// facts another account's, so they are all read again.
pub fn answer<P: SettingsPort>(port: &mut P, answer: SettingsAnswer) {
    let s = port.settings();
    match answer {
        SettingsAnswer::Account(facts) => s.account = Held::Ready(facts),
        SettingsAnswer::Models(facts) => s.models = Held::Ready(facts),
        SettingsAnswer::Agents(facts) => s.agents = Held::Ready(facts),
        SettingsAnswer::Servers(rows) => s.servers = Held::Ready(rows),
        SettingsAnswer::Policy(facts) => s.policy = Held::Ready(facts),
        SettingsAnswer::Look(facts) => {
            s.locale = facts.language;
            s.look = Held::Ready(facts);
        },
        SettingsAnswer::Push(facts) => s.push = Held::Ready(facts),
        SettingsAnswer::Update(facts) => s.update = Held::Ready(facts),
        SettingsAnswer::About(facts) => s.about = Held::Ready(facts),
        SettingsAnswer::Instances(rows) => s.instances = rows,
        SettingsAnswer::Kept(ticket) => {
            // Why: discard-ok: a kept choice needs nothing put back.
            let _undo = settle(s, ticket);
        },
        SettingsAnswer::Unkept { ticket, problem } => unkept(s, ticket, problem),
        SettingsAnswer::Copied => s.copied = true,
        SettingsAnswer::SignedOut => {
            close_sheet(s);
            s.open = None;
        },
        SettingsAnswer::Switched => {
            close_sheet(s);
            let locale = s.locale;
            enter(port, locale);
        },
        SettingsAnswer::Refused { asked, problem } => refused(s, asked, problem),
    }
}
