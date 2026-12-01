//! When the draft asks for a list: "/" opening the draft with no space after
//! it asks for the session's commands, and a word starting "@" at the end of
//! the draft for the project's files. What follows the trigger is the
//! query. A choice rewrites the draft in the form the engine reads: the
//! command's own line, and the file named after "@".

/// What the draft's end asks for, with the query typed after the trigger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trigger {
    Command(String),
    Mention(String),
}

#[must_use]
pub fn trigger(text: &str) -> Option<Trigger> {
    if let Some(rest) = text.strip_prefix('/') {
        return (!rest.contains(char::is_whitespace)).then(|| Trigger::Command(rest.to_owned()));
    }
    let word = text.rsplit(char::is_whitespace).next()?;
    let query = word.strip_prefix('@')?;
    (!query.contains('@')).then(|| Trigger::Mention(query.to_owned()))
}

// Why: a chosen command becomes the draft's line, ready for its arguments.
#[must_use]
pub fn with_command(name: &str) -> String {
    format!("/{name} ")
}

// Why: the "@" word at the draft's end becomes the chosen file's path.
#[must_use]
pub fn with_mention(text: &str, path: &str) -> String {
    let kept = match text.rfind('@') {
        Some(at) if matches!(trigger(text), Some(Trigger::Mention(_))) => {
            text.get(..at).unwrap_or(text)
        },
        _ => text,
    };
    format!("{kept}@{path} ")
}
