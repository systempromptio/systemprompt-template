//! The fixed shapes the inline reader matches at one place: a mention
//! token, an email, a link, a bare https address and a code span. Each
//! answers how many chars it covers, or nothing.

const LABEL_MAX: usize = 120;
const LINK_LABEL_MAX: usize = 300;
const LINK_URL_MAX: usize = 2000;
const HTTPS: &str = "https://";
const USER: &str = "](user:";

fn text(c: &[char], from: usize, to: usize) -> String {
    c.get(from..to).unwrap_or_default().iter().collect()
}

fn starts(c: &[char], at: usize, word: &str) -> bool {
    word.chars()
        .enumerate()
        .all(|(n, w)| c.get(at + n) == Some(&w))
}

pub(super) fn find(c: &[char], word: &[char], from: usize) -> Option<usize> {
    if word.is_empty() || c.len() < word.len() {
        return None;
    }
    (from..=c.len() - word.len()).find(|&at| c.get(at..at + word.len()) == Some(word))
}

// Why: core's grammar, `@[label](user:id)` with a label of 1 to 120 chars
// holding none of []() or a newline and an id with no space or ')'.
pub(super) fn token_at(c: &[char], i: usize) -> Option<(String, String, usize)> {
    if !starts(c, i, "@[") {
        return None;
    }
    let from = i + 2;
    let mut end = from;
    while c
        .get(end)
        .is_some_and(|ch| !matches!(ch, '[' | ']' | '(' | ')' | '\n'))
    {
        end += 1;
    }
    let len = end - from;
    if len == 0 || len > LABEL_MAX || !starts(c, end, USER) {
        return None;
    }
    let id_from = end + USER.len();
    let mut id_end = id_from;
    while c
        .get(id_end)
        .is_some_and(|ch| *ch != ')' && !ch.is_whitespace())
    {
        id_end += 1;
    }
    if id_end == id_from || c.get(id_end) != Some(&')') {
        return None;
    }
    Some((text(c, from, end), text(c, id_from, id_end), id_end + 1))
}

const fn domain_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '-'
}

fn label_end(c: &[char], from: usize) -> usize {
    let mut end = from;
    while c.get(end).is_some_and(|ch| domain_char(*ch)) {
        end += 1;
    }
    end
}

pub(super) fn email_len(c: &[char], i: usize) -> Option<usize> {
    let mut at = i;
    while c
        .get(at)
        .is_some_and(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '+' | '-'))
    {
        at += 1;
    }
    if at == i || c.get(at) != Some(&'@') {
        return None;
    }
    let first = label_end(c, at + 1);
    if first == at + 1 {
        return None;
    }
    let mut end = first;
    let mut labels = 1;
    while c.get(end) == Some(&'.') {
        let next = label_end(c, end + 1);
        if next == end + 1 {
            break;
        }
        end = next;
        labels += 1;
    }
    (labels >= 2).then_some(end - i)
}

// Why: only https leaves the page; any other scheme, or an address with
// no host, stays text. The address is given back as a browser writes it.
#[must_use]
pub fn https_href(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once(':')?;
    if !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let rest = rest.strip_prefix("//")?;
    let cut = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, tail) = rest.split_at(cut);
    if host.is_empty() || host.contains(['\\', '@', ' ']) {
        return None;
    }
    let tail = if tail.starts_with('/') {
        tail.to_owned()
    } else {
        format!("/{tail}")
    };
    Some(format!("{HTTPS}{}{tail}", host.to_ascii_lowercase()))
}

pub(super) fn link_parts(c: &[char], i: usize) -> Option<(String, String, usize)> {
    if c.get(i) != Some(&'[') {
        return None;
    }
    let from = i + 1;
    let mut end = from;
    while c.get(end).is_some_and(|ch| !matches!(ch, '[' | ']' | '\n')) {
        end += 1;
    }
    let len = end - from;
    if len == 0 || len > LINK_LABEL_MAX || !starts(c, end, "](") {
        return None;
    }
    let url_from = end + 2;
    let mut url_end = url_from;
    while c
        .get(url_end)
        .is_some_and(|ch| !matches!(ch, '(' | ')') && !ch.is_whitespace())
    {
        url_end += 1;
    }
    let url_len = url_end - url_from;
    if url_len == 0 || url_len > LINK_URL_MAX || c.get(url_end) != Some(&')') {
        return None;
    }
    Some((text(c, from, end), text(c, url_from, url_end), url_end + 1))
}

pub(super) fn bare_url(c: &[char], i: usize) -> Option<String> {
    if !starts(c, i, HTTPS) {
        return None;
    }
    let from = i + HTTPS.len();
    let mut end = from;
    while c
        .get(end)
        .is_some_and(|ch| !ch.is_whitespace() && !matches!(ch, '<' | '>'))
    {
        end += 1;
    }
    if end == from {
        return None;
    }
    let trailing = |ch: &char| ".,;:!?'\"*_)]".contains(*ch);
    while end > i && c.get(end - 1).is_some_and(trailing) {
        end -= 1;
    }
    Some(text(c, i, end))
}

// Why: a run of backticks closes on the next run of the same length; with
// none it is the backticks as typed. One space each side of code that is
// not all spaces is padding, as Markdown reads it.
pub(super) fn code_span(c: &[char], i: usize) -> (Option<String>, usize) {
    let mut size = 0;
    while c.get(i + size) == Some(&'`') {
        size += 1;
    }
    let ticks = vec!['`'; size];
    let mut close = find(c, &ticks, i + size);
    while let Some(at) = close {
        let before = at.checked_sub(1).and_then(|b| c.get(b)) == Some(&'`');
        let after = c.get(at + size) == Some(&'`');
        if !(before || after) {
            break;
        }
        close = find(c, &ticks, at + 1);
    }
    let Some(close) = close else {
        return (None, i + size);
    };
    let inner = text(c, i + size, close);
    let padded = inner.chars().count() >= 3
        && inner.starts_with(' ')
        && inner.ends_with(' ')
        && inner.chars().any(|ch| !ch.is_whitespace());
    let code = if padded {
        inner.get(1..inner.len() - 1).unwrap_or_default().to_owned()
    } else {
        inner
    };
    (Some(code), close + size)
}
