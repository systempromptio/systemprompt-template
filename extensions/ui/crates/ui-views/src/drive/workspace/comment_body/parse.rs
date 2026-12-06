//! The block reader: paragraphs split by blank lines, bullet and numbered
//! lists, and fenced code, which keeps its text as typed.

use super::inline::{Inline, parse_inline};

/// One block of a comment's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    List {
        ordered: bool,
        items: Vec<Vec<Inline>>,
    },
    Code(String),
}

const INDENT_MAX: usize = 3;
const FENCE_MIN: usize = 3;
const DIGITS_MAX: usize = 9;

fn indent(line: &str) -> Option<&str> {
    let bare = line.trim_start_matches(' ');
    (line.len() - bare.len() <= INDENT_MAX).then_some(bare)
}

fn fence(line: &str) -> Option<String> {
    let bare = indent(line)?;
    let mark = bare.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let run: String = bare.chars().take_while(|c| *c == mark).collect();
    (run.chars().count() >= FENCE_MIN).then_some(run)
}

fn closes(line: &str, run: &str) -> bool {
    let bare = line.trim();
    let mark = run.chars().next();
    !bare.is_empty()
        && bare.chars().count() >= run.chars().count()
        && bare.chars().all(|c| Some(c) == mark)
}

// Why: a marker (`-`, `*`, `+`, or 1 to 9 digits and `.` or `)`), then
// at least one space or tab, then the item's words.
fn item(line: &str) -> Option<(bool, &str)> {
    let bare = indent(line)?;
    let digits = bare.chars().take_while(char::is_ascii_digit).count();
    let (ordered, rest) = if digits > 0 {
        if digits > DIGITS_MAX {
            return None;
        }
        let rest = bare.get(digits..)?;
        (true, rest.strip_prefix(['.', ')'])?)
    } else {
        (false, bare.strip_prefix(['-', '*', '+'])?)
    };
    let words = rest.trim_start_matches([' ', '\t']);
    (words.len() < rest.len()).then_some((ordered, words))
}

fn continues(line: &str) -> bool {
    let bare = line.trim_start_matches(' ');
    line.len() - bare.len() >= 2 && bare.chars().next().is_some_and(|c| !c.is_whitespace())
}

fn flush(paragraph: &mut Vec<&str>, blocks: &mut Vec<Block>) {
    if !paragraph.is_empty() {
        blocks.push(Block::Paragraph(parse_inline(
            &paragraph.join("\n"),
            0,
            false,
        )));
        paragraph.clear();
    }
}

#[must_use]
pub fn parse_body(body: &str) -> Vec<Block> {
    let body = body.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = body.split('\n').collect();
    let mut blocks = Vec::new();
    let mut paragraph: Vec<&str> = Vec::new();
    let mut i = 0;
    while let Some(line) = lines.get(i) {
        if let Some(run) = fence(line) {
            flush(&mut paragraph, &mut blocks);
            let end = (i + 1..lines.len())
                .find(|&at| lines.get(at).is_some_and(|l| closes(l, &run)))
                .unwrap_or(lines.len());
            let code = lines.get(i + 1..end).unwrap_or_default().join("\n");
            blocks.push(Block::Code(code));
            i = end + 1;
        } else if item(line).is_some() {
            flush(&mut paragraph, &mut blocks);
            i = list(&lines, i, &mut blocks);
        } else {
            if line.trim().is_empty() {
                flush(&mut paragraph, &mut blocks);
            } else {
                paragraph.push(line);
            }
            i += 1;
        }
    }
    flush(&mut paragraph, &mut blocks);
    blocks
}

// Why: consecutive items of one kind make one list; an indented line after
// an item continues it. Lists do not nest: a deeper marker is part of its
// item's words.
fn list(lines: &[&str], from: usize, blocks: &mut Vec<Block>) -> usize {
    let ordered = lines
        .get(from)
        .and_then(|l| item(l))
        .is_some_and(|(o, _)| o);
    let mut items: Vec<String> = Vec::new();
    let mut i = from;
    while let Some(line) = lines.get(i) {
        match item(line) {
            Some((kind, words)) if kind == ordered => items.push(words.to_owned()),
            _ if continues(line) && !items.is_empty() => {
                if let Some(last) = items.last_mut() {
                    last.push('\n');
                    last.push_str(line.trim());
                }
            },
            _ => break,
        }
        i += 1;
    }
    let items = items.iter().map(|w| parse_inline(w, 0, false)).collect();
    blocks.push(Block::List { ordered, items });
    i
}
