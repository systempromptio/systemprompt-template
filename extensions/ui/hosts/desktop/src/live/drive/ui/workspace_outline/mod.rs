//! The headings of an open Markdown or text document, found in its
//! paragraphs: ATX headings (one to six marks, then a space) and setext
//! headings (a line over a run of = or -), in reading order, without the
//! marks they are written with. Nothing inside a fenced block is a heading,
//! and a rule on a line of its own, after a blank line, is not one.

use systemprompt_ui_views::drive::workspace::{DocBody, DocHeading};
use systemprompt_ui_views::transcript::RowRef;

// Why: the fence's mark, so a block opened with one closes with the same.
fn fence(line: &str) -> Option<char> {
    let line = line.trim_start();
    if line.starts_with("```") {
        Some('`')
    } else if line.starts_with("~~~") {
        Some('~')
    } else {
        None
    }
}

fn atx(line: &str) -> Option<(u8, String)> {
    let line = line.trim_start();
    let marks = line.chars().take_while(|c| *c == '#').count();
    if marks == 0 || marks > 6 {
        return None;
    }
    let rest = line.get(marks..)?;
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    let trimmed = rest.trim();
    let open = trimmed.trim_end_matches('#');
    // Why: a closing run of marks counts only after a space; "C#" keeps its own.
    let text = if open.is_empty() || open.ends_with(' ') {
        open.trim_end()
    } else {
        trimmed
    };
    let level = u8::try_from(marks).ok()?;
    (!text.is_empty()).then(|| (level, text.to_owned()))
}

fn setext(line: &str, under: Option<&&str>) -> Option<(u8, String)> {
    let under = under?.trim();
    let level = if !under.is_empty() && under.chars().all(|c| c == '=') {
        1
    } else if !under.is_empty() && under.chars().all(|c| c == '-') {
        2
    } else {
        return None;
    };
    let text = line.trim();
    (!text.is_empty() && fence(text).is_none()).then(|| (level, text.to_owned()))
}

pub(super) fn headings(body: &DocBody) -> Vec<DocHeading> {
    let (DocBody::Markdown(paras) | DocBody::Text(paras)) = body else {
        return Vec::new();
    };
    let mut open: Option<char> = None;
    let mut found = Vec::new();
    for (at, para) in paras.iter().enumerate() {
        let lines: Vec<&str> = para.lines().collect();
        let mut here = 0usize;
        let mut k = 0usize;
        while k < lines.len() {
            let line = lines.get(k).copied().unwrap_or_default();
            if let Some(mark) = fence(line) {
                open = match open {
                    None => Some(mark),
                    Some(held) if held == mark => None,
                    other => other,
                };
                k += 1;
                continue;
            }
            if open.is_some() {
                k += 1;
                continue;
            }
            let (heading, used) =
                atx(line).map_or_else(|| (setext(line, lines.get(k + 1)), 2), |h| (Some(h), 1));
            if let Some((level, text)) = heading {
                let id = if here == 0 {
                    at.to_string()
                } else {
                    format!("{at}.{here}")
                };
                found.push(DocHeading {
                    id: RowRef(id),
                    paragraph: at,
                    level,
                    text,
                });
                here += 1;
                k += used;
            } else {
                k += 1;
            }
        }
    }
    found
}

#[cfg(test)]
mod tests;
