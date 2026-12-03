//! The text model of a mention-aware field.
//!
//! An `@` at the start or after
//! whitespace opens the picker with the word typed after it, the mentions
//! in a text are found by name, and Backspace inside or right after a
//! mention takes it whole. Offsets are byte offsets on char boundaries.

#[cfg(test)]
pub(crate) mod harness;
mod picker;
mod strings;
#[cfg(test)]
mod tests;
mod view;
#[cfg(test)]
mod view_tests;

pub use picker::{AGENT_ID, MentionChoice, MentionState, Person, choices, open_choices, pick};
pub use strings::MentionWords;
pub use view::MentionField;

/// The mention being typed: where its `@` is and the word after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typing {
    pub start: usize,
    pub query: String,
}

/// A text and the caret in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edited {
    pub text: String,
    pub caret: usize,
}

#[must_use]
pub fn typing(text: &str, caret: usize) -> Option<Typing> {
    let head = text.get(..caret)?;
    let at = head.rfind('@')?;
    let query = &head[at + 1..];
    if query.chars().any(char::is_whitespace) {
        return None;
    }
    let opens = head[..at]
        .chars()
        .next_back()
        .is_none_or(char::is_whitespace);
    opens.then(|| Typing {
        start: at,
        query: query.to_owned(),
    })
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[must_use]
pub fn mentions(text: &str, names: &[&str]) -> Vec<(usize, usize)> {
    let mut words: Vec<&str> = names.iter().copied().filter(|n| !n.is_empty()).collect();
    words.sort_by_key(|w| std::cmp::Reverse(w.len()));
    words.dedup();
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(rel) = text[from..].find('@') {
        let at = from + rel;
        let rest = &text[at + 1..];
        let hit = words.iter().find(|w| {
            rest.starts_with(**w) && !rest[w.len()..].chars().next().is_some_and(word_char)
        });
        match hit {
            Some(word) => {
                let end = at + 1 + word.len();
                found.push((at, end));
                from = end;
            },
            None => from = at + 1,
        }
    }
    found
}

#[must_use]
pub fn erase(text: &str, caret: usize, names: &[&str]) -> Option<Edited> {
    let (start, end) = mentions(text, names)
        .into_iter()
        .find(|(start, end)| caret > *start && caret <= *end)?;
    Some(Edited {
        text: format!("{}{}", &text[..start], &text[end..]),
        caret: start,
    })
}
