//! A block's inline Markdown: bold, italic, strike, underline, code, links
//! and mentions, read into the editor kit's marked text and written back.

use std::ops::Range;

use systemprompt_ui_components::editor::{EditMark, Inline, MarkKind};

const ESCAPABLE: &str = "\\*_`[]~<#->|.!+";
const MENTION: &str = "mention:";

#[must_use]
pub fn read_inline(src: &str) -> Inline {
    let mut out = Inline::default();
    read(src, &mut out);
    out
}

fn read(src: &str, out: &mut Inline) {
    let mut i = 0;
    while let Some(c) = src[i..].chars().next() {
        let rest = &src[i..];
        if let Some(next) = rest.strip_prefix('\\').and_then(|r| r.chars().next())
            && ESCAPABLE.contains(next)
        {
            out.text.push(next);
            i += 1 + next.len_utf8();
            continue;
        }
        let prev = src[..i].chars().next_back();
        if let Some((mark, inner, used)) = delimited(rest, prev) {
            let start = out.text.len();
            if mark == EditMark::Code {
                out.text.push_str(inner);
            } else {
                read(inner, out);
            }
            let end = out.text.len();
            if end > start {
                out.add_mark(start..end, mark);
            }
            i += used;
            continue;
        }
        out.text.push(c);
        i += c.len_utf8();
    }
}

// Why: the first unescaped `close` at or after `from`.
fn find_close(s: &str, from: usize, close: &str) -> Option<usize> {
    let mut i = from;
    while i < s.len() {
        let rest = &s[i..];
        if let Some(after) = rest.strip_prefix('\\') {
            i += 1 + after.chars().next().map_or(0, char::len_utf8);
            continue;
        }
        if rest.starts_with(close) {
            return Some(i);
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    None
}

fn pair<'a>(
    rest: &'a str,
    open: &str,
    close: &str,
    mark: EditMark,
) -> Option<(EditMark, &'a str, usize)> {
    let body = rest.strip_prefix(open)?;
    let end = if mark == EditMark::Code {
        body.find(close)?
    } else {
        find_close(body, 0, close)?
    };
    (end > 0).then(|| (mark, &body[..end], open.len() + end + close.len()))
}

fn italic(rest: &str, prev: Option<char>) -> Option<(EditMark, &str, usize)> {
    if prev.is_some_and(char::is_alphanumeric) || rest.starts_with("__") {
        return None;
    }
    let body = rest.strip_prefix('_')?;
    let mut from = 0;
    loop {
        let end = find_close(body, from, "_")?;
        let after = body[end + 1..].chars().next();
        if end > 0 && !after.is_some_and(char::is_alphanumeric) {
            return Some((EditMark::Italic, &body[..end], end + 2));
        }
        from = end + 1;
    }
}

fn link(rest: &str) -> Option<(EditMark, &str, usize)> {
    let body = rest.strip_prefix('[')?;
    let end = find_close(body, 0, "]")?;
    let tail = body[end + 1..].strip_prefix('(')?;
    let close = tail.find(')')?;
    let href = &tail[..close];
    let mark = href.strip_prefix(MENTION).map_or_else(
        || EditMark::Link(href.to_owned()),
        |id| EditMark::Mention(id.to_owned()),
    );
    Some((mark, &body[..end], 1 + end + 2 + close + 1))
}

// Why: CommonMark reads `*x*` as emphasis as well as `_x_`; an opener
// or closer touching a space is a literal star.
fn star(rest: &str) -> Option<(EditMark, &str, usize)> {
    if rest.starts_with("**") {
        return None;
    }
    let found = pair(rest, "*", "*", EditMark::Italic)?;
    let spaced = found.1.starts_with(char::is_whitespace) || found.1.ends_with(char::is_whitespace);
    (!spaced).then_some(found)
}

// Why: CommonMark reads `__x__` as strong emphasis, never inside a word.
fn strong(rest: &str, prev: Option<char>) -> Option<(EditMark, &str, usize)> {
    if prev.is_some_and(char::is_alphanumeric) {
        return None;
    }
    pair(rest, "__", "__", EditMark::Bold)
}

fn delimited(rest: &str, prev: Option<char>) -> Option<(EditMark, &str, usize)> {
    match rest.chars().next()? {
        '`' => pair(rest, "`", "`", EditMark::Code),
        '*' => pair(rest, "**", "**", EditMark::Bold).or_else(|| star(rest)),
        '~' => pair(rest, "~~", "~~", EditMark::Strike),
        '<' => pair(rest, "<u>", "</u>", EditMark::Underline),
        '_' if rest.starts_with("__") => strong(rest, prev),
        '_' => italic(rest, prev),
        '[' => link(rest),
        _ => None,
    }
}

const fn rank(kind: MarkKind) -> u8 {
    match kind {
        MarkKind::Link | MarkKind::Mention => 0,
        MarkKind::Bold => 1,
        MarkKind::Italic => 2,
        MarkKind::Strike => 3,
        MarkKind::Underline => 4,
        MarkKind::Code => 5,
    }
}

const fn opener(mark: &EditMark) -> &'static str {
    match mark {
        EditMark::Link(_) | EditMark::Mention(_) => "[",
        EditMark::Bold => "**",
        EditMark::Italic => "_",
        EditMark::Strike => "~~",
        EditMark::Underline => "<u>",
        EditMark::Code => "`",
    }
}

fn closer(mark: &EditMark) -> String {
    match mark {
        EditMark::Link(href) => format!("]({href})"),
        EditMark::Mention(id) => format!("]({MENTION}{id})"),
        EditMark::Underline => "</u>".to_owned(),
        other => opener(other).to_owned(),
    }
}

// Why: `brackets` is false when the block holds no link and no `](`, so
// no bracket can read back as a link; footnotes (`[^1]`) and reference
// links (`[a][b]`) then stay as written. A `~` reads as strike only
// doubled, so a lone one inside the text stays bare.
fn escape(text: &str, brackets: bool, out: &mut String) {
    let chars: Vec<char> = text.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        let word = |j: Option<usize>| {
            j.and_then(|j| chars.get(j))
                .is_some_and(|c| c.is_alphanumeric())
        };
        let tilde = |j: Option<usize>| j.and_then(|j| chars.get(j)).is_none_or(|c| *c == '~');
        let needed = match c {
            '\\' | '*' | '`' => true,
            '[' | ']' => brackets,
            '~' => tilde(i.checked_sub(1)) || tilde(Some(i + 1)),
            '_' => !(word(i.checked_sub(1)) && word(Some(i + 1))),
            '<' => chars[i..].starts_with(&['<', 'u']) || chars[i..].starts_with(&['<', '/']),
            _ => false,
        };
        if needed {
            out.push('\\');
        }
        out.push(*c);
    }
}

fn active(inline: &Inline, range: &Range<usize>) -> Vec<EditMark> {
    let mut marks: Vec<EditMark> = inline
        .marks
        .iter()
        .filter(|m| m.range.start <= range.start && m.range.end >= range.end)
        .map(|m| m.mark.clone())
        .collect();
    marks.sort_by_key(|m| rank(m.kind()));
    marks.dedup();
    marks
}

#[must_use]
pub fn write_inline(inline: &Inline) -> String {
    let mut cuts: Vec<usize> = vec![0, inline.text.len()];
    for m in &inline.marks {
        cuts.extend([m.range.start, m.range.end]);
    }
    cuts.retain(|c| *c <= inline.text.len() && inline.text.is_char_boundary(*c));
    cuts.sort_unstable();
    cuts.dedup();
    let brackets = inline.text.contains("](")
        || inline
            .marks
            .iter()
            .any(|m| matches!(m.mark, EditMark::Link(_) | EditMark::Mention(_)));
    let mut out = String::new();
    let mut stack: Vec<EditMark> = Vec::new();
    for w in cuts.windows(2) {
        let range = w[0]..w[1];
        let want = active(inline, &range);
        let keep = stack.iter().zip(&want).take_while(|(a, b)| a == b).count();
        while stack.len() > keep {
            if let Some(m) = stack.pop() {
                out.push_str(&closer(&m));
            }
        }
        for m in &want[keep..] {
            out.push_str(opener(m));
            stack.push(m.clone());
        }
        let text = &inline.text[range];
        if stack.contains(&EditMark::Code) {
            out.push_str(text);
        } else {
            escape(text, brackets, &mut out);
        }
    }
    while let Some(m) = stack.pop() {
        out.push_str(&closer(&m));
    }
    out
}
