//! The Markdown source view: the live document written out as Markdown,
//! read only, as the web workspace's source.js writes it. Edits happen in
//! the rich view, so both always show the same session state.

use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::model::{BlockStyle, EditorChrome, InlineMark, MarkSet};
use super::words::ChromeWords as W;

pub(super) const SOURCE_KEY: &str = "editor-source-view";

/// A run of a block's text with its marks and link.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SourceRun {
    pub text: String,
    pub marks: MarkSet,
    pub link: Option<String>,
}

/// What a block of the source is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceKind {
    Text {
        style: BlockStyle,
        level: u8,
    },
    Divider,
    PageBreak,
    Table(Vec<Vec<String>>),
    // Why: a block the editor keeps but cannot draw; its own source, or
    // its label as a comment when it has none.
    Opaque {
        source: Option<String>,
        label: String,
    },
}

/// One block of the document as the source writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceBlock {
    pub kind: SourceKind,
    pub runs: Vec<SourceRun>,
}

fn inline(runs: &[SourceRun]) -> String {
    let wraps = [
        (InlineMark::Bold, "**"),
        (InlineMark::Italic, "_"),
        (InlineMark::Strike, "~~"),
        (InlineMark::Code, "`"),
    ];
    runs.iter()
        .map(|run| {
            let mut text = run.text.clone();
            for (mark, wrap) in wraps {
                if run.marks.has(mark) {
                    text = format!("{wrap}{text}{wrap}");
                }
            }
            match &run.link {
                Some(href) => format!("[{text}]({href})"),
                None => text,
            }
        })
        .collect()
}

fn table(rows: &[Vec<String>]) -> String {
    let line = |cells: &Vec<String>| {
        let cells: Vec<String> = cells
            .iter()
            .map(|c| c.replace('|', "\\|").replace('\n', " "))
            .collect();
        format!("| {} |", cells.join(" | "))
    };
    let mut out: Vec<String> = rows.iter().map(line).collect();
    let width = rows.first().map_or(1, Vec::len);
    out.insert(1.min(out.len()), format!("|{}", " --- |".repeat(width)));
    out.join("\n")
}

fn block(b: &SourceBlock, counters: &mut Vec<usize>) -> String {
    let text = inline(&b.runs);
    let SourceKind::Text { style, level } = &b.kind else {
        counters.clear();
        return match &b.kind {
            SourceKind::Divider => "---".to_owned(),
            SourceKind::PageBreak => "<div style=\"page-break-after: always\"></div>".to_owned(),
            SourceKind::Table(rows) => table(rows),
            SourceKind::Opaque { source, label } => source
                .clone()
                .unwrap_or_else(|| format!("<!-- {label} -->")),
            SourceKind::Text { .. } => text,
        };
    };
    let depth = usize::from((*level).max(1));
    if !matches!(style, BlockStyle::Numbered | BlockStyle::Bulleted) {
        counters.clear();
    }
    let pad = "  ".repeat(depth - 1);
    match style {
        BlockStyle::Paragraph => text,
        BlockStyle::Heading1 => format!("# {text}"),
        BlockStyle::Heading2 => format!("## {text}"),
        BlockStyle::Heading3 => format!("### {text}"),
        BlockStyle::Bulleted => format!("{pad}- {text}"),
        BlockStyle::Numbered => {
            counters.resize(counters.len().max(depth), 0);
            counters.truncate(depth);
            counters[depth - 1] += 1;
            format!("{pad}{}. {text}", counters[depth - 1])
        },
        BlockStyle::Quote => format!("> {text}"),
        BlockStyle::Code => {
            let raw: String = b.runs.iter().map(|r| r.text.as_str()).collect();
            format!("```\n{raw}\n```")
        },
    }
}

const fn listed(b: &SourceBlock) -> bool {
    matches!(
        b.kind,
        SourceKind::Text {
            style: BlockStyle::Bulleted | BlockStyle::Numbered,
            ..
        }
    )
}

#[must_use]
pub fn markdown_source(blocks: &[SourceBlock]) -> String {
    let mut out = String::new();
    let mut counters = Vec::new();
    let mut previous: Option<&SourceBlock> = None;
    for b in blocks {
        if let Some(p) = previous {
            out.push_str(if listed(p) && listed(b) { "\n" } else { "\n\n" });
        }
        out.push_str(&block(b, &mut counters));
        previous = Some(b);
    }
    out.push('\n');
    out
}

impl EditorChrome {
    // Why: ToggleSource's answer: the host hands the document's blocks to
    // show the source, or none to go back to the rich view.
    pub fn show_source(&mut self, blocks: Option<&[SourceBlock]>) {
        self.source = blocks.map(markdown_source);
    }
}

pub(super) fn view<S: 'static>(t: &Tokens, locale: Locale, size: SizeClass, markdown: &str) -> El {
    let code = CodeBlock::new("editor-markdown", markdown)
        .locale(locale)
        .language("markdown")
        .wrap(true)
        .size_class(size)
        .view(t, |_: &mut S| {});
    col()
        .key(SOURCE_KEY)
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .gap(t.layout.space.xs)
        .px(t.layout.space.md)
        .child(typography::meta(t, size, W::SourceNote.text(locale)).wrap())
        .child(
            ScrollArea::new("editor-source-scroll")
                .child(code)
                .build(t)
                .grow(1.0),
        )
}
