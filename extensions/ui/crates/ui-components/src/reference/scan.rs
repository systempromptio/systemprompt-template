//! Finding references in a text: `#group` and `@person` marks that name a
//! known group or person, in the order they are written.

use std::ops::Range;

use super::{KnownReferences, Reference, with_known};
use crate::mention_field::marked;

const OPENERS: &[char] = &[
    '(', '[', '{', '"', '\'', '\u{201c}', '\u{2018}', '\u{ab}', '*', '>', ',',
];

fn opens(text: &str, at: usize) -> bool {
    text[..at]
        .chars()
        .next_back()
        .is_none_or(|c| c.is_whitespace() || OPENERS.contains(&c))
}

fn code_spans(text: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut from = 0;
    while let Some(rel) = text[from..].find('`') {
        let start = from + rel;
        let fence = if text[start..].starts_with("```") {
            "```"
        } else {
            "`"
        };
        let body = start + fence.len();
        let end = text[body..]
            .find(fence)
            .map_or(text.len(), |e| body + e + fence.len());
        if fence == "`" && end == text.len() && !text[body..].contains('`') {
            from = body;
            continue;
        }
        spans.push(start..end);
        from = end;
    }
    spans
}

fn url_spans(text: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut start = None;
    for (i, c) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        match (c.is_whitespace(), start) {
            (true, Some(s)) => {
                let word = &text[s..i];
                if word.contains("://") || word.starts_with("www.") || word.starts_with("mailto:") {
                    spans.push(s..i);
                }
                start = None;
            },
            (false, None) => start = Some(i),
            _ => {},
        }
    }
    spans
}

fn clean(names: &[String], sigil: char) -> Vec<String> {
    names
        .iter()
        .map(|n| n.trim().trim_start_matches(sigil).to_owned())
        .filter(|n| !n.is_empty())
        .collect()
}

fn found(
    text: &str,
    sigil: char,
    names: &[String],
    skip: &[Range<usize>],
) -> Vec<(Range<usize>, String)> {
    let names = clean(names, sigil);
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    marked(text, sigil, &refs, true)
        .into_iter()
        .filter(|(start, _, _)| opens(text, *start) && !skip.iter().any(|r| r.contains(start)))
        .map(|(start, end, i)| (start..end, names[i].clone()))
        .collect()
}

#[must_use]
pub fn references(
    text: &str,
    groups: &[String],
    people: &[String],
) -> Vec<(Range<usize>, Reference)> {
    if !text.contains('#') && !text.contains('@') {
        return Vec::new();
    }
    let mut skip = code_spans(text);
    skip.extend(url_spans(text));
    let mut all: Vec<(Range<usize>, Reference)> = found(text, '#', groups, &skip)
        .into_iter()
        .map(|(r, n)| (r, Reference::Group(n)))
        .chain(
            found(text, '@', people, &skip)
                .into_iter()
                .map(|(r, n)| (r, Reference::Person(n))),
        )
        .collect();
    all.sort_by_key(|(r, _)| r.start);
    all
}

#[must_use]
pub fn references_known(text: &str) -> Vec<(Range<usize>, Reference)> {
    with_known(|KnownReferences { groups, people }| references(text, groups, people))
}

#[must_use]
pub fn distinct(found: &[(Range<usize>, Reference)]) -> Vec<Reference> {
    let mut out: Vec<Reference> = Vec::new();
    for (_, reference) in found {
        if !out.contains(reference) {
            out.push(reference.clone());
        }
    }
    out
}
