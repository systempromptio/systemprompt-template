//! Every word the composer shows, so the view bodies hold none.

pub const COMPOSER: &str = "Message composer";
pub const MESSAGE: &str = "Message";
pub const PLACEHOLDER: &str = "Ask for a change, a review or an answer";
pub const PLACEHOLDER_STREAMING: &str = "Add to the request while it runs";
pub const SEND: &str = "Send";
pub const SENDING: &str = "Sending";
pub const STOP: &str = "Stop";
pub const ATTACH: &str = "Attach files";
pub const ATTACHMENTS: &str = "Attachments";
pub const NO_MODEL: &str = "Choose a model";
pub const GREETING: &str = "What should we work on?";
pub const SUGGESTIONS: &str = "Suggestions";
pub const NOT_SENT: &str = "Message not sent";
pub const NEXT_SEND: &str = "Your message is kept here. Send it again when ready.";

#[must_use]
pub fn model(name: &str) -> String {
    format!("Model: {name}, change model")
}

#[must_use]
pub fn remove(name: &str) -> String {
    format!("Remove {name}")
}
