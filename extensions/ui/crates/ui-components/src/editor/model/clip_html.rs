//! A fragment written as HTML.
//!
//! The form other apps paste with formatting: one element per block, and
//! the marks of each run of text as nested inline elements, closed and
//! reopened at every mark boundary so the tags always nest.

use super::clip::ClipFragment;
use super::doc::EditBlock;
use super::inline::{EditMark, Inline};
use super::kind::BlockKind;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn open(mark: &EditMark) -> String {
    match mark {
        EditMark::Bold => "<strong>".to_owned(),
        EditMark::Italic => "<em>".to_owned(),
        EditMark::Underline => "<u>".to_owned(),
        EditMark::Strike => "<s>".to_owned(),
        EditMark::Code => "<code>".to_owned(),
        EditMark::Link(href) => format!("<a href=\"{}\">", escape(href)),
        EditMark::Mention(id) => format!("<span data-mention=\"{}\">", escape(id)),
    }
}

const fn close(mark: &EditMark) -> &'static str {
    match mark {
        EditMark::Bold => "</strong>",
        EditMark::Italic => "</em>",
        EditMark::Underline => "</u>",
        EditMark::Strike => "</s>",
        EditMark::Code => "</code>",
        EditMark::Link(_) => "</a>",
        EditMark::Mention(_) => "</span>",
    }
}

pub(crate) fn inline_html(inline: &Inline) -> String {
    let mut cuts: Vec<usize> = vec![0, inline.text.len()];
    for m in &inline.marks {
        cuts.extend([m.range.start, m.range.end]);
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut out = String::new();
    for pair in cuts.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let on: Vec<&EditMark> = inline
            .marks
            .iter()
            .filter(|m| m.range.start <= a && m.range.end >= b)
            .map(|m| &m.mark)
            .collect();
        for m in &on {
            out.push_str(&open(m));
        }
        out.push_str(&escape(&inline.text[a..b]));
        for m in on.iter().rev() {
            out.push_str(close(m));
        }
    }
    out
}

fn block_html(b: &EditBlock) -> String {
    let body = b.cells.first().map(inline_html).unwrap_or_default();
    match &b.kind {
        BlockKind::Paragraph => format!("<p>{body}</p>"),
        BlockKind::Heading { level } => format!("<h{level}>{body}</h{level}>"),
        BlockKind::Bullet { .. } | BlockKind::Todo { .. } => format!("<ul><li>{body}</li></ul>"),
        BlockKind::Ordered { .. } => format!("<ol><li>{body}</li></ol>"),
        BlockKind::Quote => format!("<blockquote>{body}</blockquote>"),
        BlockKind::Code { .. } => format!("<pre><code>{body}</code></pre>"),
        BlockKind::Divider | BlockKind::PageBreak => "<hr>".to_owned(),
        BlockKind::Row { header, .. } => {
            let tag = if *header { "th" } else { "td" };
            let mut cells = String::new();
            for c in &b.cells {
                for part in ["<", tag, ">", &inline_html(c), "</", tag, ">"] {
                    cells.push_str(part);
                }
            }
            format!("<table><tr>{cells}</tr></table>")
        },
        BlockKind::Image { alt } => {
            format!("<p>{}</p>", escape(alt.as_deref().unwrap_or_default()))
        },
        BlockKind::Opaque { label } => format!("<p>{}</p>", escape(label)),
    }
}

#[must_use]
pub fn fragment_html(fragment: &ClipFragment) -> String {
    fragment.blocks.iter().map(block_html).collect()
}
