//! What the Chat destination does beside drawing it: the conversation the
//! top of the stack names is asked of the host once (home's draft is taken
//! and sent with a new one), each state the host reports is folded into
//! the transcript and the composer, dictation's words land in the draft,
//! and every press of the transcript and the composer becomes an ask.

use std::time::SystemTime;

use systemprompt_mobile::{ConversationSnapshot, MobileError, StreamPhase};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::chat::{ChatAsk, ChatPage, Held, Opening, opening_of, page_of};
use super::chat_model::{composer_phase, refold};
use super::{Dictation, HostAction, PhoneShell};

pub(super) fn ask(shell: &mut PhoneShell, ask: ChatAsk) {
    shell.ask(HostAction::Chat(ask));
}

// Why: the conversation page nearest the top of the stack is the one held;
// a page pushed over it (an approval it holds, the agents) keeps it.
fn wanted(shell: &PhoneShell) -> Option<ChatPage> {
    shell
        .stack
        .routes()
        .iter()
        .rev()
        .filter_map(page_of)
        .find(|page| *page != ChatPage::Agents)
}

fn agent(shell: &PhoneShell) -> Option<String> {
    shell.chat.chosen.clone().or_else(|| {
        shell
            .home
            .snapshot
            .as_ref()
            .and_then(|home| home.agents.as_ref())
            .and_then(|agents| agents.first())
            .map(|profile| profile.name.clone())
    })
}

fn hold(shell: &mut PhoneShell, held: Option<Held>) {
    if shell.chat.held.is_some() {
        ask(shell, ChatAsk::Release);
    }
    let chat = &mut shell.chat;
    chat.generation = chat.generation.wrapping_add(1);
    chat.held.clone_from(&held);
    chat.snapshot = None;
    chat.opening = Opening::Opening;
    chat.transcript = Default::default();
    chat.sent = 0;
    let generation = chat.generation;
    match held {
        Some(Held::New { agent }) => ask(shell, ChatAsk::Start { agent, generation }),
        Some(Held::Past(context)) => ask(
            shell,
            ChatAsk::Open {
                context,
                generation,
            },
        ),
        None => {},
    }
}

/// Run every frame: holds the conversation the stack names, starting a new
/// one with home's draft when home sent one, and puts dictation's words in
/// the draft.
pub fn follow(shell: &mut PhoneShell) {
    let fresh = !shell.home.composer.draft.text.trim().is_empty();
    let want = match wanted(shell) {
        Some(ChatPage::New) => agent(shell).map(|agent| Held::New { agent }),
        Some(ChatPage::Past(context)) => Some(Held::Past(context)),
        Some(ChatPage::Agents) | None => None,
    };
    let new_send = fresh && matches!(want, Some(Held::New { .. }));
    if want != shell.chat.held || new_send {
        hold(shell, want);
    }
    if new_send {
        let draft = std::mem::take(&mut shell.home.composer);
        let text = draft.draft.text.clone();
        shell.chat.composer = draft;
        ask(shell, ChatAsk::Send { text });
    }
    dictated(shell);
}

fn dictated(shell: &mut PhoneShell) {
    if shell.chat.held.is_none() {
        return;
    }
    let Some(Dictation::Heard { words }) = shell.platform.dictation.clone() else {
        return;
    };
    shell.platform.dictation = None;
    let draft = &mut shell.chat.composer.draft;
    let text = match draft.text.trim_end() {
        "" => words.trim().to_owned(),
        held => format!("{held} {}", words.trim()),
    };
    *draft = TextEdit::new(&text);
    ask(shell, ChatAsk::Dictated { words });
}

/// Puts the held conversation's latest state in the shell, unless it is of
/// a conversation the person has left.
pub fn receive(
    shell: &mut PhoneShell,
    generation: u64,
    snapshot: ConversationSnapshot,
    now: SystemTime,
) {
    if generation != shell.chat.generation {
        return;
    }
    let chat = &mut shell.chat;
    if snapshot.sent.len() > chat.sent {
        chat.composer.accepted();
    }
    chat.sent = snapshot.sent.len();
    chat.composer.phase = composer_phase(&snapshot);
    chat.opening = Opening::Open;
    chat.snapshot = Some(snapshot);
    chat.at = Some(now);
    refold(shell);
}

/// The held conversation could not be opened or started.
pub fn open_failed(shell: &mut PhoneShell, generation: u64, error: &MobileError) {
    if generation == shell.chat.generation {
        shell.chat.opening = opening_of(error);
        refold(shell);
    }
}

// Why: Try again on a stream that ended failed follows it again; on a
// conversation that did not open, it is asked for again.
pub(super) fn retry(shell: &mut PhoneShell) {
    let failed_stream = shell
        .chat
        .snapshot
        .as_ref()
        .is_some_and(|s| matches!(s.stream, StreamPhase::Failed { .. }));
    if failed_stream {
        ask(shell, ChatAsk::Retry);
        return;
    }
    if matches!(shell.chat.opening, Opening::Failed { .. }) {
        let held = shell.chat.held.take();
        hold(shell, held);
    }
}
