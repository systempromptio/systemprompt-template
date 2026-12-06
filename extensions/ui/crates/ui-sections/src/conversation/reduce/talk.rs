//! The open conversation's presses: a send, a stop, the composer's sheets
//! and one message's menu.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::super::intent::ConversationIntent as I;
use super::super::port::{ConversationPort, ConversationRequest as R, MessageAct};
use super::super::problem::{ConversationCapability, ConversationProblem};
use super::super::state::{ComposerSheet, ConversationState, Feel, Follow, PassingWord};
use super::super::transcript::{Transcript, Turn};
use super::{refuse, serves};

const fn close_menus(s: &mut ConversationState) {
    s.message_menu = None;
    s.selecting = None;
    s.sheet = None;
}

// Why: the draft stays until the host has taken it, so a refused send
// keeps it. With nothing open the send starts a conversation first.
fn send<P: ConversationPort>(port: &mut P) {
    let s = port.conversation();
    let text = s.draft.text.trim().to_owned();
    if text.is_empty() || s.open.as_ref().is_some_and(Transcript::busy) {
        return;
    }
    let start = if s.open.is_none() {
        let Some(agent) = s.starting_agent().map(|a| a.name.clone()) else {
            refuse(s, ConversationProblem::NoAgent);
            return;
        };
        s.open = Some(Transcript::with(agent.clone(), None));
        s.tools_open.clear();
        Some(agent)
    } else {
        None
    };
    if let Some(open) = s.open.as_mut() {
        open.turn = Turn::Sending;
        open.send_failed = None;
    }
    close_menus(s);
    s.follow = Follow::Latest;
    s.feels.push(Feel::Commit);
    if let Some(agent) = start {
        port.request(R::Start { agent });
    }
    port.request(R::Send { text });
}

fn stop<P: ConversationPort>(port: &mut P) {
    let s = port.conversation();
    let streaming = s.open.as_ref().is_some_and(|o| o.turn == Turn::Streaming);
    if !streaming || !serves(s, ConversationCapability::Stop) {
        return;
    }
    if let Some(open) = s.open.as_mut() {
        open.turn = Turn::Stopping;
    }
    s.feels.push(Feel::Stop);
    port.request(R::Stop);
}

pub(super) fn turn<P: ConversationPort>(port: &mut P, intent: I) {
    match intent {
        I::NewChat => {
            let s = port.conversation();
            close_menus(s);
            s.open = None;
            s.tools_open.clear();
            s.follow = Follow::Latest;
            port.request(R::Leave);
        },
        I::StartWith(agent) => {
            let s = port.conversation();
            if s.agents.iter().any(|a| a.name == agent) {
                close_menus(s);
                s.agent = Some(agent.clone());
                s.open = Some(Transcript::with(agent.clone(), None));
                s.tools_open.clear();
                s.follow = Follow::Latest;
                port.request(R::Start { agent });
            }
        },
        I::Send => send(port),
        I::Stop => stop(port),
        I::RetrySend => {
            let failed = port.conversation().open.as_mut().filter(|o| !o.busy());
            if let Some(open) = failed {
                open.send_failed = None;
                open.turn = Turn::Sending;
                port.request(R::RetrySend);
            }
        },
        I::ToggleTools(line) => {
            let open = &mut port.conversation().tools_open;
            match open.iter().position(|at| *at == line) {
                Some(at) => {
                    open.remove(at);
                },
                None => open.push(line),
            }
        },
        I::OpenArtifact(id) => {
            if serves(port.conversation(), ConversationCapability::Artifacts) {
                port.request(R::OpenArtifact(id));
            }
        },
        I::ScrolledAway => {
            let s = port.conversation();
            if s.follow == Follow::Latest {
                s.follow = Follow::Reading { unseen: false };
            }
        },
        I::ScrolledToLatest | I::JumpToLatest => port.conversation().follow = Follow::Latest,
        I::Suggest(text) => port.conversation().draft = TextEdit::new(text),
        _ => {},
    }
}

fn pick_mention(s: &mut ConversationState, id: &crate::row::RowRef) {
    let Some(label) = s.mentions.iter().find(|m| &m.id == id).map(|m| &m.label) else {
        return;
    };
    let draft = s.draft.text.trim_end();
    let gap = if draft.is_empty() { "" } else { " " };
    s.draft = TextEdit::new(format!("{draft}{gap}@{label} "));
    s.sheet = None;
}

pub(super) fn compose<P: ConversationPort>(port: &mut P, intent: I) {
    let s = port.conversation();
    match intent {
        I::OpenAgents => {
            close_menus(s);
            s.sheet = Some(ComposerSheet::Agents);
        },
        I::PickAgent(name) => {
            if s.agents.iter().any(|a| a.name == name) {
                s.agent = Some(name);
            }
            s.sheet = None;
        },
        I::OpenMentions => {
            if serves(s, ConversationCapability::Mentions) {
                close_menus(s);
                s.sheet = Some(ComposerSheet::Mentions);
                s.mention_query = TextEdit::default();
                s.mentions.clear();
                port.request(R::SearchMentions {
                    query: String::new(),
                });
            }
        },
        I::PickMention(id) => pick_mention(s, &id),
        I::CloseSheet => s.sheet = None,
        I::Attach => {
            if serves(s, ConversationCapability::Attachments) {
                port.request(R::Attach);
            }
        },
        I::Detach(at) if at < s.attachments.len() => {
            port.request(R::Detach(at));
        },
        _ => {},
    }
}

fn act<P: ConversationPort>(port: &mut P, act: MessageAct, line: usize) {
    let s = port.conversation();
    close_menus(s);
    if s.line_text(line).is_some() && serves(s, act.capability()) {
        port.request(R::Message { act, line });
    }
}

pub(super) fn message<P: ConversationPort>(port: &mut P, intent: &I) {
    let s = port.conversation();
    match *intent {
        I::OpenMessageMenu(line) => {
            if s.line_text(line).is_some() {
                close_menus(s);
                s.message_menu = Some(line);
                s.feels.push(Feel::Snap);
            }
        },
        I::Copy(line) => {
            close_menus(s);
            let text = s.line_text(line).map(str::to_owned);
            if let Some(text) = text.filter(|_| serves(s, ConversationCapability::Copy)) {
                s.notice = Some(PassingWord::Copied);
                port.request(R::Copy { text });
            }
        },
        I::SelectText(line) => {
            close_menus(s);
            s.selecting = s.line_text(line).map(|_| line);
        },
        I::CloseMessageMenu | I::CloseSelect => close_menus(s),
        I::Retry(line) => act(port, MessageAct::Retry, line),
        I::EditResend(line) => act(port, MessageAct::EditResend, line),
        I::Revert(line) => act(port, MessageAct::Revert, line),
        _ => {},
    }
}
