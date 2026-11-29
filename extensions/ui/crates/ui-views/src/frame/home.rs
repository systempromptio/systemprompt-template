//! The main area with no session open: a greeting that names what to do
//! next and its key, over the centred composer the frame docks below it.

use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::commands::command;
use super::{FrameCommand, FrameIntent, strings};

// Why: the sidebar holds the one filled New session; the greeting names its
// key instead of repeating the button.
pub fn home(t: &Tokens) -> El {
    let keys = command(FrameIntent::NewSession.command_id()).and_then(FrameCommand::keybind_label);
    EmptyState::new("home", strings::NO_SESSION_OPEN)
        .description(strings::home_body(keys.as_deref()))
        .build(t)
}
