//! A reply's text split into its words and its progress notes: Cloud writes
//! each note as a paragraph of its own in bold, and the chat draws it as a
//! quiet line instead.

use super::CloudChatLineKind;

fn note(paragraph: &str) -> Option<&str> {
    let inner = paragraph.strip_prefix("**")?.strip_suffix("**")?.trim();
    (!inner.is_empty() && !inner.contains("**")).then_some(inner)
}

#[must_use]
pub fn notes_of(text: &str, kind: CloudChatLineKind) -> Vec<(CloudChatLineKind, String)> {
    let mut out: Vec<(CloudChatLineKind, String)> = Vec::new();
    let mut words: Vec<&str> = Vec::new();
    let flush = |words: &mut Vec<&str>, out: &mut Vec<(CloudChatLineKind, String)>| {
        if !words.is_empty() {
            out.push((kind, words.join("\n\n")));
            words.clear();
        }
    };
    for paragraph in text.split("\n\n").map(str::trim).filter(|p| !p.is_empty()) {
        match note(paragraph) {
            Some(said) => {
                flush(&mut words, &mut out);
                out.push((CloudChatLineKind::Note, said.to_owned()));
            },
            None => words.push(paragraph),
        }
    }
    flush(&mut words, &mut out);
    out
}
