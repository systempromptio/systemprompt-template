//! The `{{name}}` placeholder syntax the `DynWork` tables use: filling it, and
//! reading which placeholders a text carries.

use super::catalogue::Arg;

const OPEN: &str = "{{";
const CLOSE: &str = "}}";

enum Piece<'a> {
    Plain(&'a str),
    Name(&'a str),
}

fn is_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find(OPEN) {
        let (before, tail) = rest.split_at(open);
        out.push(Piece::Plain(before));
        let inner = tail.strip_prefix(OPEN).unwrap_or(tail);
        match inner.split_once(CLOSE) {
            Some((name, after)) if is_name(name) => {
                out.push(Piece::Name(name));
                rest = after;
            },
            _ => {
                out.push(Piece::Plain(OPEN));
                rest = inner;
            },
        }
    }
    out.push(Piece::Plain(rest));
    out
}

#[must_use]
pub fn fill(text: &str, args: &[Arg<'_>]) -> String {
    let mut out = String::with_capacity(text.len());
    for piece in pieces(text) {
        match piece {
            Piece::Plain(plain) => out.push_str(plain),
            Piece::Name(name) => {
                if let Some((_, value)) = args.iter().find(|(key, _)| *key == name) {
                    out.push_str(value);
                } else {
                    out.push_str(OPEN);
                    out.push_str(name);
                    out.push_str(CLOSE);
                }
            },
        }
    }
    out
}

#[must_use]
pub fn placeholders(text: &str) -> Vec<&str> {
    let mut names: Vec<&str> = pieces(text)
        .into_iter()
        .filter_map(|piece| match piece {
            Piece::Name(name) => Some(name),
            Piece::Plain(_) => None,
        })
        .collect();
    names.sort_unstable();
    names
}

#[must_use]
pub(super) fn without_placeholders(text: &str) -> String {
    pieces(text)
        .into_iter()
        .map(|piece| match piece {
            Piece::Plain(plain) => plain,
            Piece::Name(_) => " ",
        })
        .collect()
}

#[must_use]
pub fn single_brace(text: &str) -> bool {
    let plain = without_placeholders(text);
    plain.match_indices('{').any(|(at, _)| {
        plain
            .get(at + 1..)
            .and_then(|after| after.split_once('}'))
            .is_some_and(|(name, _)| {
                !name.is_empty() && name.chars().all(|c| c.is_ascii_alphabetic())
            })
    })
}
