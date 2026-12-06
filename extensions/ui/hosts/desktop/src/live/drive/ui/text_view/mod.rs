//! The words a text document is shown as: JSON that parses is laid out two
//! spaces a level, every token as it was written (a big number, a repeated
//! key, an escape, a bracket inside a string), an empty object or array on
//! its line; JSON that does not parse, and any other text, shows as it is.

use serde::de::IgnoredAny;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::drive::workspace::DocBody;

use super::super::super::LiveApp;

mod sniff;
mod words;

// Why: a document is JSON by its format or its type, whatever its name.
#[must_use]
pub(super) fn is_json(format: &str, mime: &str) -> bool {
    format == "json" || mime == "application/json" || mime.ends_with("+json")
}

fn newline(out: &mut String, depth: usize) {
    out.push('\n');
    for _ in 0..depth {
        out.push_str("  ");
    }
}

// Why: the text is already known to parse, so its tokens are only spaced
// and broken into lines, never read back out, which would lose a big
// number's digits or the order of a repeated key.
fn lay_out(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let (mut depth, mut inside, mut escaped) = (0usize, false, false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if inside {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                inside = false;
            }
            continue;
        }
        match c {
            '"' => {
                inside = true;
                out.push(c);
            },
            '{' | '[' => {
                let close = if c == '{' { '}' } else { ']' };
                while chars.next_if(|n| n.is_whitespace()).is_some() {}
                out.push(c);
                if chars.next_if_eq(&close).is_some() {
                    out.push(close);
                } else {
                    depth += 1;
                    newline(&mut out, depth);
                }
            },
            '}' | ']' => {
                depth = depth.saturating_sub(1);
                newline(&mut out, depth);
                out.push(c);
            },
            ',' => {
                out.push(c);
                newline(&mut out, depth);
            },
            ':' => out.push_str(": "),
            c if c.is_whitespace() => {},
            c => out.push(c),
        }
    }
    out
}

// Why: what the viewer shows for this text.
#[must_use]
pub(super) fn shown(text: &str, (format, mime): (&str, &str)) -> String {
    if is_json(format, mime) && serde_json::from_str::<IgnoredAny>(text).is_ok() {
        lay_out(text)
    } else {
        text.to_owned()
    }
}

// Why: the name its extension is sniffed from, from the opened document
// and from the list before it opens.
#[must_use]
pub(super) fn name_of(app: &LiveApp, id: &DocumentId) -> String {
    let actions = &app.drive.actions;
    if let Some(d) = actions.open.as_ref().filter(|d| &d.document.id == id) {
        return d.document.name.clone();
    }
    actions
        .items
        .iter()
        .find(|i| &i.id == id)
        .map(|i| i.name.clone())
        .unwrap_or_default()
}

// Why: past the cap the text is not drawn and the person is sent to the
// download; under it the text is laid out and given a line-number gutter,
// as one paragraph so blank lines keep their numbers.
#[must_use]
pub(super) fn body(
    text: &str,
    name: &str,
    (format, mime): (&str, &str),
    locale: Locale,
) -> DocBody {
    if text.len() > sniff::CAP {
        return DocBody::Failed {
            cause: words::TextViewWords::TooLarge.text(locale).to_owned(),
        };
    }
    let format = if sniff::json_by_name(name) && sniff::textual(name, mime, format).is_some() {
        "json"
    } else {
        format
    };
    DocBody::Text(vec![sniff::numbered(&shown(text, (format, mime)))])
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod sniff_tests;
