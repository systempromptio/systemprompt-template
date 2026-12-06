//! What the host heard back: the list, the agents, the open transcript, a
//! change taken and every refusal, each put where the page shows it.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::super::naming;
use super::super::port::{
    ConversationAnswer, ConversationAsked, ConversationPort, ConversationRequest,
};
use super::super::problem::ConversationProblem;
use super::super::sessions::{SessionsHeard, Undo};
use super::super::state::{ConversationState, Feel, Follow, Ticket};
use super::super::transcript::{Transcript, TranscriptLoad, Turn};
use super::refuse;
use crate::row::RowRef;

// Why: a read that answers while a change is in flight still lists the
// rows as they were before it; the list keeps showing the change until
// its own answer comes.
fn heard_sessions(s: &mut ConversationState, heard: SessionsHeard) {
    let SessionsHeard {
        mut rows,
        archived,
        more,
    } = heard;
    for change in &s.sessions.changing {
        match &change.undo {
            Undo::Row { row, .. } => rows.retain(|r| r.id != row.id),
            Undo::Title { row, .. } => {
                let shown = s.sessions.row(row).map(|r| r.title.clone());
                if let (Some(title), Some(found)) = (shown, rows.iter_mut().find(|r| &r.id == row))
                {
                    found.title = title;
                }
            },
        }
    }
    let listed = |row: &RowRef| rows.iter().any(|r| &r.id == row);
    if s.menu.as_ref().is_some_and(|row| !listed(row)) {
        s.menu = None;
    }
    if s.renaming.as_ref().is_some_and(|row| !listed(row)) {
        s.renaming = None;
    }
    if s.deleting.as_ref().is_some_and(|row| !listed(row)) {
        s.deleting = None;
    }
    s.sessions.name_unnamed(&mut rows);
    s.sessions.rows = Some(rows);
    s.sessions.archived = archived;
    s.sessions.more = more;
    s.sessions.read_failed = None;
}

// Why: only the conversation on screen is replaced, and only by itself read
// again: a late read of one the person has left changes nothing. A send the
// host took clears the draft; a line that arrives while the reader is
// scrolled up is marked unseen.
fn heard_transcript(s: &mut ConversationState, mut next: Transcript) {
    let Some(shown) = s.open.as_ref().filter(|shown| shown.continues_into(&next)) else {
        return;
    };
    next.settled = if shown.load == TranscriptLoad::Loading && shown.lines.is_empty() {
        next.lines.len()
    } else {
        shown.lines.len().min(next.lines.len())
    };
    if naming::unnamed(&next.title, &next.agent) {
        next.title.clone_from(&shown.title);
    }
    if naming::unnamed(&next.title, &next.agent)
        && let (Some(row), Some(prompt)) = (next.conversation.clone(), next.first_prompt())
        && let Some(title) = s.sessions.title_from(&row, prompt)
    {
        next.title = title;
    }
    let took = next.sent > shown.sent && next.send_failed.is_none();
    let newly_failed = next.send_failed.is_some() && next.send_failed != shown.send_failed;
    let grew = next.lines.len() > shown.lines.len();
    if took {
        s.draft = TextEdit::default();
    }
    if newly_failed {
        s.feels.push(Feel::Refused);
    }
    if grew && matches!(s.follow, Follow::Reading { .. }) {
        s.follow = Follow::Reading { unseen: true };
    }
    s.open = Some(next);
}

fn change_refused(s: &mut ConversationState, ticket: Ticket, problem: ConversationProblem) {
    let Some(at) = s.sessions.changing.iter().position(|c| c.ticket == ticket) else {
        return;
    };
    let gone = s.sessions.changing.remove(at);
    s.sessions.undo(gone.undo);
    refuse(s, problem);
}

fn refused(s: &mut ConversationState, asked: ConversationAsked, problem: ConversationProblem) {
    match asked {
        ConversationAsked::Sessions => s.sessions.read_failed = Some(problem),
        ConversationAsked::Change(ticket) => change_refused(s, ticket, problem),
        ConversationAsked::Open => {
            let cause = problem.text(s.locale);
            if let Some(open) = s.open.as_mut() {
                open.load = TranscriptLoad::Failed { cause };
            }
        },
        ConversationAsked::Send => {
            if let Some(open) = s.open.as_mut() {
                open.turn = Turn::Idle;
                open.send_failed = Some(problem);
            }
            s.feels.push(Feel::Refused);
        },
        ConversationAsked::Stop => {
            if let Some(open) = s.open.as_mut().filter(|o| o.turn == Turn::Stopping) {
                open.turn = Turn::Streaming;
            }
            refuse(s, problem);
        },
        ConversationAsked::Mentions => {
            s.sheet = None;
            refuse(s, problem);
        },
        ConversationAsked::Attach | ConversationAsked::Artifact | ConversationAsked::Message(_) => {
            refuse(s, problem);
        },
    }
}

pub fn answer<P: ConversationPort>(port: &mut P, answer: ConversationAnswer) {
    let s = port.conversation();
    match answer {
        ConversationAnswer::Sessions(heard) => heard_sessions(s, *heard),
        ConversationAnswer::Agents(agents) => {
            if s.agent
                .as_ref()
                .is_some_and(|name| agents.iter().all(|a| &a.name != name))
            {
                s.agent = None;
            }
            s.agents = agents;
        },
        ConversationAnswer::Transcript(next) => heard_transcript(s, *next),
        ConversationAnswer::Changed(ticket) => {
            s.sessions.changing.retain(|c| c.ticket != ticket);
            port.request(ConversationRequest::ReadSessions);
        },
        ConversationAnswer::Mentions(found) => s.mentions = found,
        ConversationAnswer::Attachments(held) => s.attachments = held,
        ConversationAnswer::Refused { asked, problem } => refused(s, asked, problem),
    }
}
