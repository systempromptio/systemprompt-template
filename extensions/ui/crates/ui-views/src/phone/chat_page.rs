//! The Chat destination drawn: the agents page, or the conversation on the
//! shared transcript with the composer docked under it, a line per call it
//! holds for approval (opening the request), and every press of them turned
//! into an ask or a step of the shell's own.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::chat::{AGENTS, ChatAsk, ChatPage, ID, NEW, page_of};
use super::chat_flow::{ask, retry};
use super::chat_model::{agents, extras};
use super::{HostAction, PhoneShell, Route, approvals};
use crate::composer::{ComposerHost, ComposerIntent, ComposerOffers, Placement, composer_with};
use crate::governance::touch_height;
use crate::runs::AgentsIntent;
use crate::transcript::{RowRef, TranscriptHost, TranscriptIntent, transcript};

const HELD: &str = "Waiting for your approval";
const OPEN: &str = "Open";

const TRANSCRIPT: TranscriptHost<PhoneShell> = TranscriptHost {
    read: |s| &s.chat.transcript,
    write: |s| &mut s.chat.transcript,
    send: on_transcript,
};

const COMPOSER: ComposerHost<PhoneShell> = ComposerHost {
    state: |s| &mut s.chat.composer,
    send: on_composer,
    offers: ComposerOffers {
        attach: true,
        edit_last: false,
        commands: false,
        mentions: false,
    },
};

fn on_transcript(shell: &mut PhoneShell, intent: TranscriptIntent) {
    match intent {
        // Why: a held call's request is answered on its own page.
        TranscriptIntent::FocusHeld(RowRef(call)) => {
            shell.stack.push(approvals::request_route(&call));
        },
        TranscriptIntent::Retry(_) | TranscriptIntent::RetryLoad => retry(shell),
        TranscriptIntent::ToggleRow(_) | TranscriptIntent::JumpToEnd => {
            shell.chat.transcript.apply(&intent);
        },
        // Why: the library hands the whole conversation; nothing is earlier.
        // Why: the phone draws no message actions (`message_actions` stays
        // off), so nothing asks it to copy or revert.
        TranscriptIntent::LoadEarlier
        | TranscriptIntent::CopyMessage(_)
        | TranscriptIntent::RevertTo(_) => {},
    }
}

fn on_composer(shell: &mut PhoneShell, intent: ComposerIntent) {
    match intent {
        ComposerIntent::Send => {
            if shell.chat.composer.can_send() {
                let text = shell.chat.composer.draft.text.clone();
                ask(shell, ChatAsk::Send { text });
            }
        },
        ComposerIntent::Stop => ask(shell, ChatAsk::Stop),
        ComposerIntent::Attach => shell.ask(HostAction::PickAttachment),
        ComposerIntent::RemoveAttachment(RowRef(index)) => {
            if let Ok(index) = index.parse::<u32>() {
                ask(shell, ChatAsk::Detach { index });
            }
        },
        ComposerIntent::PickModel => shell.stack.push(Route {
            destination: ID.to_owned(),
            page: Some(AGENTS.to_owned()),
        }),
        ComposerIntent::Dictate => {
            let listening = matches!(
                shell.platform.dictation,
                Some(super::Dictation::Listening { .. })
            );
            shell.platform.dictation = None;
            shell.ask(if listening {
                HostAction::StopDictation
            } else {
                HostAction::StartDictation
            });
        },
        // Why: a phone conversation has no last message to edit here and
        // no suggestions under it.
        // Why: nor commands, mentions or a pasted image (none offered).
        ComposerIntent::EditLast
        | ComposerIntent::UseSuggestion(_)
        | ComposerIntent::Commands
        | ComposerIntent::Mentions
        | ComposerIntent::Command(_)
        | ComposerIntent::Mention(_)
        | ComposerIntent::PasteImage => {},
    }
}

fn on_agents(shell: &mut PhoneShell, intent: AgentsIntent) {
    match intent {
        AgentsIntent::Refresh => ask(shell, ChatAsk::RefreshAgents),
        AgentsIntent::Choose(RowRef(name)) => {
            shell.chat.chosen = Some(name);
            let below = shell.stack.routes().iter().rev().nth(1).and_then(page_of);
            if below == Some(ChatPage::New) {
                shell.stack.pop();
            } else {
                shell.open(Route {
                    destination: ID.to_owned(),
                    page: Some(NEW.to_owned()),
                });
            }
        },
    }
}

// Why: the agents page's retry raises the page's own intent, so the touch
// table names the control that reaches it.
fn refresh_agents(shell: &mut PhoneShell) {
    on_agents(shell, AgentsIntent::Refresh);
}

// Why: the type of a picked file, from its extension; the instance checks
// it again against its limits before any upload starts.
fn mime_of(name: &str) -> &'static str {
    let extension = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    match extension.as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("heic") => "image/heic",
        Some("pdf") => "application/pdf",
        Some("txt") => "text/plain",
        Some("md") => "text/markdown",
        Some("csv") => "text/csv",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}

/// Attaches a file the person picked to the held conversation.
pub fn attach(shell: &mut PhoneShell, name: String, bytes: Vec<u8>) {
    let mime = mime_of(&name).to_owned();
    ask(shell, ChatAsk::Attach { name, mime, bytes });
}

fn held_line(t: &Tokens, call: &str, tool: &str, size: SizeClass) -> El {
    let route = approvals::request_route(call);
    let open = ButtonProps::new(format!("held-open-{call}"), OPEN)
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |shell: &mut PhoneShell| {
            shell.stack.push(route.clone())
        })
        .min_h(touch_height(t, size));
    row()
        .key(format!("held-{call}"))
        .role("group")
        .label(format!("{HELD}: {tool}"))
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            typography::meta(t, size, format!("{HELD}: {tool}"))
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        )
        .child(open)
}

pub(super) fn page(t: &'static Tokens, shell: &PhoneShell, route: &Route, size: SizeClass) -> El {
    match page_of(route) {
        Some(ChatPage::Agents) | None => {
            crate::runs::agents(t, &agents(shell), size, on_agents, refresh_agents)
        },
        Some(ChatPage::New | ChatPage::Past(_)) => {
            transcript(t, &shell.chat.transcript, TRANSCRIPT, size)
        },
    }
}

pub(super) fn composer(
    t: &'static Tokens,
    shell: &PhoneShell,
    route: &Route,
    size: SizeClass,
) -> Option<El> {
    if !matches!(page_of(route), Some(ChatPage::New | ChatPage::Past(_))) {
        return None;
    }
    let mut state = shell.chat.composer.clone();
    state.model = match &shell.chat.held {
        Some(super::chat::Held::New { agent }) => Some(agent.clone()),
        _ => None,
    };
    let held = shell.chat.snapshot.iter().flat_map(|s| s.held.iter());
    let lines: Vec<El> = held
        .map(|call| held_line(t, call.call_id.as_str(), &call.tool, size))
        .collect();
    let docked = composer_with(
        t,
        &state,
        COMPOSER,
        (size, Placement::Docked),
        &extras(shell),
    );
    Some(
        col()
            .key("chat-dock")
            .w_full()
            .gap(t.layout.space.xs)
            .children(lines)
            .child(docked),
    )
}
