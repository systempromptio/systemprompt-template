//! Every word the composer shows, so the view bodies hold none.

pub(crate) const COMPOSER: &str = "Message composer";
pub(crate) const MESSAGE: &str = "Message";
pub(crate) const PLACEHOLDER: &str = "Ask for a change, a review or an answer";
pub(crate) const PLACEHOLDER_STREAMING: &str = "Add to the request while it runs";
pub(crate) const SEND: &str = "Send";
pub(crate) const SENDING: &str = "Sending";
pub(crate) const STOP: &str = "Stop";
pub(crate) const ATTACH: &str = "Attach files";
pub(crate) const ATTACHMENTS: &str = "Attachments";
pub(crate) const NO_MODEL: &str = "Choose a model";
pub(crate) const GREETING: &str = "What should we work on?";
pub(crate) const SUGGESTIONS: &str = "Suggestions";
pub(crate) const NOT_SENT: &str = "Message not sent";
pub(crate) const NEXT_SEND: &str = "Your message is kept here. Send it again when ready.";
pub(crate) const STOPPING: &str = "Stopping";
pub(crate) const STOPPED: &str = "You stopped this reply. Send a message to continue.";
pub(crate) const NOT_DONE: &str = "That did nothing";
pub(crate) const DICTATE: &str = "Dictate";
pub(crate) const STOP_DICTATION: &str = "Stop dictating";
pub(crate) const LISTENING: &str = "Listening";
pub(crate) const UPLOAD_OPENING: &str = "Reading";
pub(crate) const UPLOADED: &str = "Ready";
pub(crate) const NO_GIT: &str = "No Git";
pub(crate) const NO_GIT_LABEL: &str = "Not a git repository";
pub(crate) const CONTEXT: &str = "Session context";

#[must_use]
pub(crate) fn project(name: &str) -> String {
    format!("Project: {name}, switch project")
}

#[must_use]
pub(crate) fn branch(name: &str) -> String {
    format!("Branch: {name}")
}

#[must_use]
pub(crate) fn agent(name: &str) -> String {
    format!("Agent: {name}")
}

#[must_use]
pub(crate) fn heard(words: &str) -> String {
    format!("Heard: {}", words.trim())
}

// Why: sent of total in whole kilobytes, so the figure moves as it uploads
// without a figure per byte.
#[must_use]
pub(crate) fn uploading(sent: u64, total: u64) -> String {
    let kb = |n: u64| n.div_ceil(1024);
    format!("{} of {} KB", kb(sent), kb(total))
}

#[must_use]
pub(crate) fn model(name: &str) -> String {
    format!("Model: {name}, change model")
}

// Why: the meter's words, labelled and short at every size (thousands
// with one decimal), so the action row never shows a bare figure; the exact
// count is the tooltip's.
#[must_use]
pub(crate) fn tokens(n: u64) -> String {
    if n >= 1_000 {
        let tenths = n / 100;
        format!("{}.{}k tokens", tenths / 10, tenths % 10)
    } else {
        format!("{n} tokens")
    }
}

#[must_use]
pub(crate) fn tokens_label(n: u64) -> String {
    format!(
        "Tokens used this session: {}",
        crate::transcript::tokens_words(n)
    )
}

#[must_use]
pub(crate) fn remove(name: &str) -> String {
    format!("Remove {name}")
}
