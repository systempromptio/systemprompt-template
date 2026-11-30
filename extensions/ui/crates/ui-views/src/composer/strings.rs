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

// Why: the meter's words, labelled and short at every size (thousands
// with one decimal), so the action row never shows a bare figure; the exact
// count is the tooltip's.
#[must_use]
pub fn tokens(n: u64) -> String {
    if n >= 1_000 {
        let tenths = n / 100;
        format!("{}.{}k tokens", tenths / 10, tenths % 10)
    } else {
        format!("{n} tokens")
    }
}

#[must_use]
pub fn tokens_label(n: u64) -> String {
    format!(
        "Tokens used this session: {}",
        crate::transcript::tokens_words(n)
    )
}

#[must_use]
pub fn remove(name: &str) -> String {
    format!("Remove {name}")
}
