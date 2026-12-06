//! The inline reader: one construct at a place, or the char as text.
//!
//! A mention token and an email are matched before any emphasis, so the
//! dots, underscores and the @ inside them never split a name. Links and
//! emphasis stop opening at `MAX_DEPTH`, so a hostile body cannot make the
//! reader recurse deeply.

use super::scan::{bare_url, code_span, email_len, find, https_href, link_parts, token_at};

pub const MAX_DEPTH: usize = 4;

/// One run of a comment's inline text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Code(String),
    Strong(Vec<Self>),
    Em(Vec<Self>),
    Link { href: String, label: Vec<Self> },
    // Why: `id` is none for a person written as an email.
    Mention { label: String, id: Option<String> },
}

type Found = Option<(Inline, usize)>;

#[must_use]
pub fn parse_inline(text: &str, depth: usize, in_link: bool) -> Vec<Inline> {
    let chars: Vec<char> = text.chars().collect();
    inline(&chars, depth, in_link)
}

fn push(out: &mut Vec<Inline>, node: Inline) {
    if let (Inline::Text(add), Some(Inline::Text(last))) = (&node, out.last_mut()) {
        last.push_str(add);
        return;
    }
    out.push(node);
}

fn inline(c: &[char], depth: usize, in_link: bool) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(ch) = c.get(i) {
        if let Some((node, end)) = scan(c, i, depth, in_link) {
            push(&mut out, node);
            i = end;
        } else {
            push(&mut out, Inline::Text(ch.to_string()));
            i += 1;
        }
    }
    out
}

fn alnum(ch: Option<&char>) -> bool {
    ch.is_some_and(|ch| ch.is_alphanumeric())
}

fn space(ch: Option<&char>) -> bool {
    ch.is_none_or(|ch| ch.is_whitespace())
}

fn before(c: &[char], i: usize) -> Option<&char> {
    i.checked_sub(1).and_then(|b| c.get(b))
}

fn slice(c: &[char], from: usize, to: usize) -> &[char] {
    c.get(from..to).unwrap_or_default()
}

fn scan(c: &[char], i: usize, depth: usize, in_link: bool) -> Found {
    let ch = *c.get(i)?;
    let prev = before(c, i);
    if ch == '@' {
        return mention_at(c, i);
    }
    if ch == '`' {
        let (code, end) = code_span(c, i);
        let node = code.map_or_else(|| Inline::Text("`".repeat(end - i)), Inline::Code);
        return Some((node, end));
    }
    if alnum(Some(&ch))
        && !alnum(prev)
        && let Some(len) = email_len(c, i)
    {
        let words = slice(c, i, i + len).iter().collect();
        return Some((Inline::Text(words), i + len));
    }
    if depth >= MAX_DEPTH {
        return None;
    }
    if ch == '[' && !in_link {
        return link_at(c, i, depth);
    }
    if ch == 'h' && !in_link && !alnum(prev) {
        return bare_url_at(c, i);
    }
    if ch == '*' || ch == '_' {
        return emphasis_at(c, i, depth, in_link);
    }
    None
}

fn mention_at(c: &[char], i: usize) -> Found {
    if let Some((label, id, end)) = token_at(c, i) {
        return Some((
            Inline::Mention {
                label,
                id: Some(id),
            },
            end,
        ));
    }
    // Why: a person written as an email, `@ana.ruiz@example.com`, is one
    // mention.
    if alnum(before(c, i)) {
        return None;
    }
    let len = email_len(c, i + 1)?;
    let label = slice(c, i + 1, i + 1 + len).iter().collect();
    Some((Inline::Mention { label, id: None }, i + 1 + len))
}

// Why: an image, `![alt](https://…)`, reads as its `!` and a link; a
// link to any other scheme stays text.
fn link_at(c: &[char], i: usize, depth: usize) -> Found {
    let (label, url, end) = link_parts(c, i)?;
    let href = https_href(&url)?;
    let label = parse_inline(&label, depth + 1, true);
    Some((Inline::Link { href, label }, end))
}

fn bare_url_at(c: &[char], i: usize) -> Found {
    let raw = bare_url(c, i)?;
    let href = https_href(&raw)?;
    let end = i + raw.chars().count();
    let label = vec![Inline::Text(raw)];
    Some((Inline::Link { href, label }, end))
}

// Why: `**x**` and `__x__` are bold, `*x*` and `_x_` italic. A marker
// needs text right inside it, and an underscore never opens or closes
// inside a word, so `snake_case_name` stays as typed.
fn emphasis_at(c: &[char], i: usize, depth: usize, in_link: bool) -> Found {
    let mark = *c.get(i)?;
    let double = c.get(i + 1) == Some(&mark);
    let size = if double { 2 } else { 1 };
    if mark == '_' && alnum(before(c, i)) {
        return None;
    }
    let inside = c.get(i + size);
    if space(inside) || inside == Some(&mark) {
        return None;
    }
    let token = vec![mark; size];
    let from = i + size;
    let mut close = find(c, &token, from);
    while let Some(at) = close {
        if closes(c, (at, from), size, mark) {
            break;
        }
        close = find(c, &token, at + 1);
    }
    let close = close?;
    let kids = inline(slice(c, from, close), depth + 1, in_link);
    let node = if double {
        Inline::Strong(kids)
    } else {
        Inline::Em(kids)
    };
    Some((node, close + size))
}

fn closes(c: &[char], (close, from): (usize, usize), size: usize, mark: char) -> bool {
    let prev = before(c, close);
    if close == from || space(prev) || c.get(close + size) == Some(&mark) {
        return false;
    }
    if size == 1 && prev == Some(&mark) {
        return false;
    }
    !(mark == '_' && alnum(c.get(close + size)))
}
