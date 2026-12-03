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

pub(crate) fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn prefix_len(rest: &str, name: &str, fold: bool) -> Option<usize> {
    let mut chars = rest.char_indices();
    for wanted in name.chars() {
        let (_, got) = chars.next()?;
        let same = if fold {
            got.to_lowercase().eq(wanted.to_lowercase())
        } else {
            got == wanted
        };
        if !same {
            return None;
        }
    }
    Some(chars.next().map_or(rest.len(), |(i, _)| i))
}

#[must_use]
pub fn marked(text: &str, sigil: char, names: &[&str], fold: bool) -> Vec<(usize, usize, usize)> {
    let mut words: Vec<(usize, &str)> = names
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, n)| !n.is_empty())
        .collect();
    words.sort_by_key(|(_, w)| std::cmp::Reverse(w.chars().count()));
    words.dedup_by(|a, b| a.1 == b.1);
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(rel) = text[from..].find(sigil) {
        let at = from + rel;
        let rest = &text[at + sigil.len_utf8()..];
        let hit = words.iter().find_map(|(i, w)| {
            prefix_len(rest, w, fold)
                .filter(|len| !rest[*len..].chars().next().is_some_and(word_char))
                .map(|len| (*i, len))
        });
        match hit {
            Some((i, len)) => {
                let end = at + sigil.len_utf8() + len;
                found.push((at, end, i));
                from = end;
            },
            None => from = at + sigil.len_utf8(),
        }
    }
    found
}

#[must_use]
pub fn mentions(text: &str, names: &[&str]) -> Vec<(usize, usize)> {
    marked(text, '@', names, false)
        .into_iter()
        .map(|(start, end, _)| (start, end))
        .collect()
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
