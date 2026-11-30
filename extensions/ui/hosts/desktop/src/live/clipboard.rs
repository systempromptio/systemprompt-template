//! Copying a message to the system clipboard through Rune: the message's
//! own text, its parts joined by a blank line, with no tool output and no
//! text the engine added itself. A message with no text copies nothing.
//!
//! The views offer no copy action on a message yet; the request for its
//! intent is in the lane report.

use systemprompt_engine::store::PartBody;
use systemprompt_ui_views::components::theme::rune::Tx;

use super::LiveApp;

const PART_BREAK: &str = "\n\n";

/// The text a copy of the message takes, by the message's id.
#[must_use]
pub fn message_text(app: &LiveApp, message: &str) -> Option<String> {
    let open = app.open.as_ref()?;
    let entry = open
        .visible()
        .iter()
        .find(|m| m.message.id().as_str() == message)?;
    let text = entry
        .parts
        .iter()
        .filter_map(|part| match &part.body {
            PartBody::Text {
                text,
                synthetic: false,
            } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(PART_BREAK);
    (!text.trim().is_empty()).then_some(text)
}

pub fn copy_message(app: &LiveApp, message: &str, tx: &mut Tx) {
    if let Some(text) = message_text(app, message) {
        tx.copy(text);
    }
}
