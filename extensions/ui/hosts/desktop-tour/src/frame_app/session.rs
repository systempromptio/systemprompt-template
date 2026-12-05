//! The open session's state the conversation views draw:
//!
//! the transcript, the composer, the docks holding what waits in the composer's
//! place and the suggestions the home page offers, with the host's side of
//! every transcript, composer and dock intent.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase};
use systemprompt_harness::client::screen::sidebar::DayBucket;
use systemprompt_models::session::MessageWithParts;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{
    ComposerHost, ComposerIntent, ComposerOffers, ComposerState, SendPhase,
};
use systemprompt_ui_views::docks::{DockHost, DockIntent, DockRequest, DockState};
use systemprompt_ui_views::transcript::{
    RowRef, Source, TranscriptHost, TranscriptIntent, TranscriptRows, TranscriptState,
};

use super::history::{History, MODEL, NOW};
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

/// The conversation in the reading column.
///
/// `dock` is the only owner of a pending request, drawn in the composer's
/// place; the transcript holds the records and the held set derived from it.
/// `messages` are the stored messages the rows are built from, kept so the rows
/// can be built again when a request settles; a conversation seeded from rows
/// alone has none.
#[derive(Debug, Clone)]
pub struct Conversation {
    pub transcript: TranscriptState,
    pub composer: ComposerState,
    pub dock: DockState,
    pub suggestions: Vec<String>,
    pub messages: Vec<MessageWithParts>,
    pub earlier: usize,
}

impl Default for Conversation {
    fn default() -> Self {
        Self {
            transcript: TranscriptState::default(),
            composer: idle(),
            dock: DockState::default(),
            suggestions: SUGGESTIONS.map(str::to_owned).to_vec(),
            messages: Vec::new(),
            earlier: 0,
        }
    }
}

impl Conversation {
    pub fn open(history: &History) -> Self {
        Self {
            transcript: history.state(),
            dock: history.dock.clone(),
            messages: history.messages.clone(),
            earlier: history.earlier,
            ..Self::default()
        }
    }

    // Why: the transcript's held set is derived from the docks after every
    // change, never kept apart, and the rows are built again so a settled
    // request's record lands on its call.
    pub fn sync(&mut self) {
        self.transcript.set_held(held_calls(&self.dock));
        // Why: discard-ok: the tour has no window to move focus in; the
        // dock's own keys move it as a press lands.
        self.dock.take_focus();
        if self.messages.is_empty() {
            return;
        }
        let rows = TranscriptRows::build(Source {
            messages: &self.messages,
            records: &self.transcript.records,
            held: &self.transcript.held,
            first_tokens: &BTreeMap::new(),
            now_ms: NOW,
            earlier: self.earlier,
        });
        self.transcript.set_rows(rows);
    }

    // Why: the server's side of an answer, which no key reaches: it takes
    // the first answer in flight, the request leaves the docks and an
    // approval's record joins the transcript.
    pub fn confirm(&mut self) {
        let sent = self
            .dock
            .requests()
            .iter()
            .find(|r| r.in_flight())
            .map(|r| r.id().to_owned());
        let Some(id) = sent else {
            return;
        };
        if let Some(record) = self.dock.confirm(&id) {
            self.transcript.record_outcome(record);
        }
        self.sync();
    }
}

// Why: the calls whose request the docks hold, as the transcript marks
// them; a review or a notice belongs to no call.
pub fn held_calls(dock: &DockState) -> BTreeSet<String> {
    dock.requests()
        .iter()
        .filter_map(|r| match r {
            DockRequest::Approval(a) => Some(a.call.clone()),
            DockRequest::Question(q) => Some(q.call.clone()),
            DockRequest::Review(_) | DockRequest::Notice(_) => None,
            DockRequest::ArtifactAction(_) => None,
        })
        .collect()
}

pub fn idle() -> ComposerState {
    ComposerState {
        model: Some(MODEL.to_owned()),
        tokens: Some(24_630),
        ..ComposerState::default()
    }
}

const fn read(app: &FrameApp) -> &TranscriptState {
    &app.talk.transcript
}

const fn write(app: &mut FrameApp) -> &mut TranscriptState {
    &mut app.talk.transcript
}

const fn draft(app: &mut FrameApp) -> &mut ComposerState {
    &mut app.talk.composer
}

// Why: the view's own state answers the press (a row opened, the end
// followed); the waiting line on a held call brings its request forward in
// the composer's place. The harness would carry the rest.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the views' Dispatch fn pointer hands the intent over by value"
)]
pub fn apply_t(app: &mut FrameApp, intent: TranscriptIntent) {
    if let TranscriptIntent::FocusHeld(row) = &intent {
        apply_d(app, DockIntent::BringForward(row.clone()));
        apply_d(app, DockIntent::FocusDock);
    }
    app.talk.transcript.apply(&intent);
}

// Why: the docks draw the press at once (an answer in flight, a stage, the
// queue stepped); the server's confirmation is a step of its own.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the views' Dispatch fn pointer hands the intent over by value"
)]
pub fn apply_d(app: &mut FrameApp, intent: DockIntent) {
    app.talk.dock.apply(&intent);
    if intent == DockIntent::DiscardDraft {
        app.talk.composer.draft = TextEdit::default();
    }
    app.talk.sync();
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
        // Why: the file picker, the model picker, the effort levels and
        // editing the last message are other lanes' docks; the composer has
        // nothing to change.
        ComposerIntent::EditLast
        | ComposerIntent::PickEffort
        | ComposerIntent::Effort(_)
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

pub const D_HOST: DockHost<FrameApp> = DockHost {
    state: |app| &mut app.talk.dock,
    send: apply_d,
};

pub const C_HOST: ComposerHost<FrameApp> = ComposerHost {
    state: draft,
    send: apply_c,
    offers: ComposerOffers::ALL,
};
