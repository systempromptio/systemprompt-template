//! The inbox drawn from its section: the list, or the notice it holds open
//! with where opening it stands, each press sent back through the section's
//! port.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::notifications::{NotificationsPort, NotificationsState};

use super::inbox::inbox_in;
use super::opening::opening_in;
use super::Dispatch;
use crate::frame::work::Place;

// Why: `send` is how a press reaches the section: its own `dispatch`
// unless the host wraps it.
pub fn notifications_page<P: NotificationsPort + 'static>(
    t: &Tokens,
    state: &NotificationsState,
    (place, size): (Place, SizeClass),
    send: Dispatch<P>,
) -> El {
    let model = state.inbox();
    match &model.opening {
        Some(opening) => opening_in(t, opening, (size, model.locale), send),
        None => inbox_in(t, &model, (place, size), send),
    }
}
