//! Home is the empty conversation: one quiet greeting, the composer and a
//! few suggestions drawn from what the instance admits, nothing else. Counts
//! live in the drawer, not here. The suggestions and the agent the composer
//! names come from the library's home, which the host puts in
//! [`HomeState::snapshot`]; a send hands the draft to the chat destination.

use std::fmt;

use systemprompt_mobile::{Feature, HomeSnapshot};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit};

use super::{PhoneShell, Route};
use crate::composer::{
    ComposerHost, ComposerIntent, ComposerOffers, ComposerState, Placement, composer, empty_session,
};
use crate::frame::SizeClass;

// Why: the destination a home send opens, with the draft it starts from.
pub const CHAT: &str = "chat";
pub const NEW_CONVERSATION: &str = "new";

// Why: a few, not a menu; the empty conversation stays calm.
const MOST_SUGGESTIONS: usize = 3;

const SUGGESTIONS: [(Feature, &str); 4] = [
    (Feature::Approvals, "What is waiting for my approval?"),
    (Feature::Runs, "Summarise my active runs"),
    (Feature::Documents, "Find a document I worked on"),
    (Feature::Inbox, "What did I miss today?"),
];

/// What home holds: the composer's draft (kept until the chat destination
/// takes it) and the library's latest home state.
#[derive(Default)]
pub struct HomeState {
    pub composer: ComposerState,
    pub snapshot: Option<HomeSnapshot>,
}

// Why: the draft is what the person typed, which no log line carries.
impl fmt::Debug for HomeState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HomeState")
            .field("snapshot", &self.snapshot.as_ref().map(|s| &s.phase))
            .finish_non_exhaustive()
    }
}

// Why: what home offers to start from: one line per admitted feature it can
// ask about, in a fixed order, and none while chat is not admitted (there
// is nothing to send to).
#[must_use]
pub fn suggestions(snapshot: Option<&HomeSnapshot>) -> Vec<String> {
    let Some(home) = snapshot.filter(|home| home.admitted.contains(&Feature::Chat)) else {
        return Vec::new();
    };
    SUGGESTIONS
        .iter()
        .filter(|(feature, _)| home.admitted.contains(feature))
        .take(MOST_SUGGESTIONS)
        .map(|(_, words)| (*words).to_owned())
        .collect()
}

fn agent(snapshot: Option<&HomeSnapshot>) -> Option<String> {
    snapshot
        .and_then(|home| home.agents.as_ref())
        .and_then(|agents| agents.first())
        .map(|profile| profile.name.clone())
}

fn send(shell: &mut PhoneShell, intent: ComposerIntent) {
    match intent {
        ComposerIntent::Send => {
            if shell.home.composer.can_send() {
                shell.open(Route {
                    destination: CHAT.to_owned(),
                    page: Some(NEW_CONVERSATION.to_owned()),
                });
            }
        },
        ComposerIntent::UseSuggestion(row) => {
            let picked = row
                .as_str()
                .parse::<usize>()
                .ok()
                .and_then(|i| suggestions(shell.home.snapshot.as_ref()).into_iter().nth(i));
            if let Some(words) = picked {
                shell.home.composer.draft = TextEdit::new(&words);
            }
        },
        // Why: home has no reply to stop or edit, attaches nothing and
        // names the instance's agent rather than offering a model picker.
        ComposerIntent::Stop
        | ComposerIntent::EditLast
        | ComposerIntent::Attach
        | ComposerIntent::RemoveAttachment(_)
        | ComposerIntent::PickModel
        | ComposerIntent::Dictate
        | ComposerIntent::Commands
        | ComposerIntent::Mentions
        | ComposerIntent::Command(_)
        | ComposerIntent::Mention(_)
        | ComposerIntent::PasteImage => {},
    }
}

pub const HOST: ComposerHost<PhoneShell> = ComposerHost {
    state: |s| &mut s.home.composer,
    send,
    offers: ComposerOffers {
        attach: false,
        edit_last: false,
        commands: false,
        mentions: false,
    },
};

// Why: home's page: the greeting, the composer and the suggestions, which the
// frame centres in the reading column.
pub fn page(t: &Tokens, shell: &PhoneShell, size: SizeClass) -> El {
    let snapshot = shell.home.snapshot.as_ref();
    let mut state = shell.home.composer.clone();
    state.model = agent(snapshot);
    let centred = composer(t, &state, HOST, size, Placement::Centred);
    empty_session(t, &suggestions(snapshot), centred, size, send)
}
