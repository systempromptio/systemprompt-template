//! Copying a message to the system clipboard through Rune: the message's own
//! text, its parts joined by a blank line, with no tool output and no text the
//! engine added itself.
//!
//! A message with no text copies nothing. The transcript's Copy on a message
//! reaches it through `TranscriptIntent::CopyMessage`.

use systemprompt_models::session::PartBody;

use super::LiveApp;

const PART_BREAK: &str = "\n\n";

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
