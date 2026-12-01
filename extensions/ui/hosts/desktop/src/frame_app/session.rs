//! The open session's state the conversation views draw: the transcript,
//! the composer and the suggestions the home page offers, with the host's
//! side of every transcript and composer intent.

use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase};
use systemprompt_harness::client::screen::sidebar::DayBucket;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{
    ComposerHost, ComposerIntent, ComposerOffers, ComposerState, SendPhase,
};
use systemprompt_ui_views::transcript::{
    RowRef, TranscriptHost, TranscriptIntent, TranscriptState,
};

use super::history::MODEL;
use super::seed::{known, session_id};
use super::{FrameApp, talks};

const SUGGESTIONS: [&str; 3] = [
    "Review the open pull request",
    "Explain this project",
    "Fix the failing test",
];

// Why: the id the first send gives the new session, after the four the
// project lists.
const FIRST_SEND: u64 = 5;

/// The conversation in the reading column. Pending approvals are the
/// transcript's own list, answered inline.
#[derive(Clone)]
pub struct Conversation {
    pub transcript: TranscriptState,
    pub composer: ComposerState,
    pub suggestions: Vec<String>,
}

impl Default for Conversation {
    fn default() -> Self {
        Self {
            transcript: TranscriptState::default(),
            composer: idle(),
            suggestions: SUGGESTIONS.map(str::to_owned).to_vec(),
        }
    }
}

pub fn idle() -> ComposerState {
    ComposerState {
        model: Some(MODEL.to_owned()),
        tokens: Some(24_630),
        ..ComposerState::default()
    }
}

fn read(app: &FrameApp) -> &TranscriptState {
    &app.talk.transcript
}

fn write(app: &mut FrameApp) -> &mut TranscriptState {
    &mut app.talk.transcript
}

fn draft(app: &mut FrameApp) -> &mut ComposerState {
    &mut app.talk.composer
}

// Why: the view's own state answers the press (a row opened, an answer in
// flight, the end followed); the harness would carry the rest.
pub fn apply_t(app: &mut FrameApp, intent: TranscriptIntent) {
    app.talk.transcript.apply(&intent);
}

fn send(app: &mut FrameApp) {
    if !app.talk.composer.can_send() {
        return;
    }
    if app.current().is_none() {
        let words = app.talk.composer.draft.text.clone();
        let mut entry = known(FIRST_SEND, "", None, DayBucket::Today, true);
        entry.entry.title = None;
        entry.header.title = None;
        entry.header.run = RunPhase::Busy;
        app.header = HeaderState::Ready(entry.header.clone());
        app.sessions.insert(0, entry);
        app.frame.main = MainArea::Session(session_id(FIRST_SEND));
        app.talk.transcript = talks::first_send(&words);
        app.refresh();
    }
    app.talk.composer.accepted();
}

pub fn apply_c(app: &mut FrameApp, intent: ComposerIntent) {
    match intent {
        ComposerIntent::Send => send(app),
        ComposerIntent::Stop => app.talk.composer.phase = SendPhase::Idle,
        ComposerIntent::UseSuggestion(RowRef(i)) => {
            let picked = i
                .parse::<usize>()
                .ok()
                .and_then(|i| app.talk.suggestions.get(i).cloned());
            if let Some(words) = picked {
                app.talk.composer.draft = TextEdit::new(&words);
            }
        },
        // Why: the file picker, the model picker and editing the last
        // message are other lanes' docks; the composer has nothing to change.
        ComposerIntent::EditLast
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

pub const T_HOST: TranscriptHost<FrameApp> = TranscriptHost {
    read,
    write,
    send: apply_t,
};

pub const C_HOST: ComposerHost<FrameApp> = ComposerHost {
    state: draft,
    send: apply_c,
    offers: ComposerOffers::ALL,
};
