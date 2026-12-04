//! From the client's snapshots to the view models:
//!
//! phases and faults in words, rows with string ids, and the navigation a
//! snapshot implies (a completed sign-in goes home, a sign-out returns to the
//! sign-in).

mod approvals;
pub mod brain;
mod chat;
pub mod drive;
pub mod faults;
pub mod governance;
mod inbox;
pub mod knowledge;
mod lapse;
mod preferences;
mod queue;
pub(crate) mod remote;
pub mod run_words;
pub mod scheduled;
mod talk;
mod transcript;
mod words;

pub(crate) use approvals::hear as hear_approvals;
pub use approvals::queue;
pub(crate) use chat::hear as hear_sessions;
pub use chat::sessions;
pub(crate) use inbox::hear as hear_inbox;
pub use inbox::{feed, push_standing};
pub use preferences::preferences;
pub use queue::{run, run_row, runs};
pub use talk::sign_in_stage;
pub use transcript::conversation;
pub use words::{Failure, error_words, fault_words, phase, sign_in_fault_words};

use crate::live::Update;
use crate::model::SignInStage;
use crate::platform::HapticKind;
use crate::route::Screen;
use crate::state::PhoneState;

pub fn apply(s: &mut PhoneState, update: Update) {
    match update {
        Update::SignIn(snapshot) => {
            if s.routes.root() == &Screen::SignIn {
                s.signin = sign_in_stage(s.locale, &snapshot);
            }
        },
        Update::Session(snapshot) => talk::session(s, &snapshot),
        Update::Home(snapshot) => talk::home(s, &snapshot),
        Update::Approvals(snapshot) => approvals::changed(s, snapshot),
        Update::Runs(snapshot) => queue::runs_changed(s, &snapshot),
        Update::Schedules(snapshot) => s.heard_schedules(snapshot),
        Update::StartAddressFault => {
            s.start_draft.asked = false;
            s.start_draft.address_fault = true;
            s.platform().haptic(HapticKind::Refused);
        },
        Update::Run(snapshot) => s.run = run(s.locale, &snapshot),
        Update::History(snapshot) => chat::history(s, snapshot),
        Update::Agents(snapshot) => chat::directory(s, &snapshot),
        Update::Conversation(snapshot) => transcript::changed(s, &snapshot),
        Update::Inbox(snapshot) => inbox::changed(s, snapshot),
        Update::Drive(heard) => s.heard_drive(*heard),
        Update::Preferences(snapshot) => {
            s.preferences = preferences(s.locale, &snapshot);
            s.dark = s.preferences.theme.dark();
        },
        Update::Knowledge(answer) => systemprompt_ui_sections::knowledge::answer(s, *answer),
        Update::Governance(answer) => systemprompt_ui_sections::governance::answer(s, *answer),
        Update::Brain(answer) => systemprompt_ui_sections::brain::answer(s, *answer),
        Update::SignInUnavailable(failure) => {
            s.signin = SignInStage::Unavailable {
                cause: failure.text(s.locale),
            };
        },
        Update::CleartextRefused(address) => {
            s.signin =
                SignInStage::Problem(crate::model::SignInProblem::CleartextRefused { address });
        },
        Update::SignedOut => signed_out(s),
        Update::Failed(failure) => failed(s, failure.text(s.locale)),
    }
}

// Why: a call that failed outside any screen's own state, shown once.
fn failed(s: &mut PhoneState, words: String) {
    s.announcements.push(words.clone());
    s.notice = Some(words);
}

// Why: back to the sign-in, with nothing of the session kept on screen.
pub fn signed_out(s: &mut PhoneState) {
    s.forget_session();
}
