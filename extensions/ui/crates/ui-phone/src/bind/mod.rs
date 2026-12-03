//! From the client's snapshots to the view models:
//!
//! phases and faults in words, rows with string ids, and the navigation a
//! snapshot implies (a completed sign-in goes home, a sign-out returns to the
//! sign-in).

mod cadence;
mod chat;
mod drive;
mod knowledge;
mod lapse;
mod library;
mod queue;
pub(crate) mod remote;
mod schedules;
mod talk;
mod words;

pub use cadence::cadence_words;
pub use chat::conversation;
pub use library::{document, documents, inbox, preferences};
pub use queue::{approvals, run, run_row, runs};
pub use schedules::schedules;
pub use talk::sign_in_stage;
pub use words::{error_words, fault_words, phase, sign_in_fault_words};

use systemprompt_ui_components::theme::rune::TextEdit;

use crate::live::Update;
use crate::model::SignInStage;
use crate::platform::HapticKind;
use crate::route::Screen;
use crate::state::PhoneState;

pub fn apply(s: &mut PhoneState, update: Update) {
    match update {
        Update::SignIn(snapshot) => {
            if s.routes.root() == &Screen::SignIn {
                s.signin = sign_in_stage(&snapshot);
            }
        },
        Update::Session(snapshot) => talk::session(s, &snapshot),
        Update::Home(snapshot) => talk::home(s, &snapshot),
        Update::Approvals(snapshot) => {
            let next = approvals(&snapshot);
            if next.fault.is_some() && next.fault != s.approvals.fault {
                s.platform().haptic(HapticKind::Refused);
                if let Some((_, why)) = &next.fault {
                    s.announcements.push(why.clone());
                }
            }
            s.approvals = next;
        },
        Update::Runs(snapshot) => queue::runs_changed(s, &snapshot),
        Update::Schedules(snapshot) => schedules::changed(s, &snapshot),
        Update::StartAddressFault => {
            s.start_draft.asked = false;
            s.start_draft.address_fault = true;
            s.platform().haptic(HapticKind::Refused);
        },
        Update::Run(snapshot) => s.run = run(&snapshot),
        Update::History(snapshot) => chat::history(s, &snapshot),
        Update::Agents(snapshot) => {
            s.chat.agents = snapshot.agents.iter().map(|a| a.name.clone()).collect();
        },
        Update::Conversation(snapshot) => {
            let mut next = conversation(&snapshot, &s.chat.agents);
            if next.sent > s.chat.sent && next.fault.is_none() {
                s.composer = TextEdit::new("");
            }
            if next.fault.is_some() && next.fault != s.chat.fault {
                s.platform().haptic(HapticKind::Refused);
            }
            next.tools_open = std::mem::take(&mut s.chat.tools_open);
            next.session = s.chat.session.take();
            s.chat = next;
        },
        Update::Inbox(snapshot) => s.inbox = inbox(&snapshot),
        Update::Documents(snapshot) => {
            s.documents = documents(&snapshot);
            if s.documents.folder.is_none() {
                s.folders.clear();
            }
        },
        Update::Document(snapshot) => {
            let next = document(&snapshot);
            let posted = next.id == s.document.id
                && next.comments.len() > s.document.comments.len()
                && next.fault.is_none();
            if posted {
                s.comment = TextEdit::new("");
            }
            s.document = next;
        },
        Update::Preferences(snapshot) => {
            s.preferences = preferences(&snapshot);
            s.dark = s.preferences.theme.dark();
        },
        Update::Library(update) => drive::apply(s, update),
        Update::Knowledge(update) => knowledge::apply(s, update),
        Update::SignInUnavailable(cause) => s.signin = SignInStage::Unavailable { cause },
        Update::CleartextRefused(address) => {
            s.signin =
                SignInStage::Problem(crate::model::SignInProblem::CleartextRefused { address });
        },
        Update::SignedOut => signed_out(s),
        Update::Failed(words) => failed(s, words),
    }
}

// Why: a call that failed outside any screen's own state, shown once.
fn failed(s: &mut PhoneState, words: String) {
    s.announcements.push(words.clone());
    s.notice = Some(words);
}

// Why: back to the sign-in, with nothing of the session kept on screen.
pub fn signed_out(s: &mut PhoneState) {
    let viewport = s.viewport;
    s.routes.reset(Screen::SignIn);
    s.drawer.close();
    s.signin = SignInStage::default();
    s.admitted = crate::model::Admitted::default();
    s.user = None;
    s.sessions.clear();
    s.approvals = crate::model::ApprovalsModel::default();
    s.runs = crate::model::RunsModel::default();
    s.start_draft = crate::model::StartDraft::default();
    s.schedules = crate::model::SchedulesModel::default();
    s.schedule_draft = crate::model::ScheduleDraft::default();
    s.chat = crate::model::ChatModel::default();
    s.inbox = crate::model::InboxModel::default();
    s.documents = crate::model::DocumentsModel::default();
    s.folders.clear();
    s.document = crate::model::DocumentModel::default();
    s.history = crate::model::HistoryModel::default();
    s.camera = crate::model::Camera::default();
    s.viewport = viewport;
}
