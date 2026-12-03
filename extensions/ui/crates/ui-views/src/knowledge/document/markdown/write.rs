//! The editor kit's blocks written back as the knowledge base's Markdown.

use systemprompt_ui_components::editor::{BlockKind, EditBlock, Inline};

use super::PAGE_BREAK;
use super::inline::write_inline;

fn cell(block: &EditBlock) -> String {
    block.cells.first().map(write_inline).unwrap_or_default()
}

// Why: a paragraph line that would read back as another block's marker
// gets its first character escaped.
fn guard(line: &str) -> String {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let marker = line.starts_with('#')
        || line.starts_with('>')
        || line.starts_with('|')
        || line.starts_with("- ")
        || line.starts_with("+ ")
        || line.starts_with("---")
        || line.starts_with("![")
        || (line.starts_with('<') && !line.starts_with("<u>"))
        || (digits > 0 && line[digits..].starts_with(". "));
    if !marker {
        return line.to_owned();
    }
    if digits > 0 {
        return format!("{}\\{}", &line[..digits], &line[digits..]);
    }
    format!("\\{line}")
}

fn row(cells: &[Inline]) -> String {
    let cells: Vec<String> = cells
        .iter()
        .map(|c| write_inline(c).replace('|', "\\|").replace('\n', " "))
        .collect();
    format!("| {} |", cells.join(" | "))
}

fn text_block(b: &EditBlock, counters: &mut Vec<usize>) -> String {
    let level = usize::from(b.kind.level().unwrap_or(1).max(1));
    let pad = "  ".repeat(level - 1);
    if !matches!(b.kind, BlockKind::Ordered { .. }) {
        counters.truncate(level - 1);
    }
    match &b.kind {
        BlockKind::Heading { level } => format!("{} {}", "#".repeat(usize::from(*level)), cell(b)),
        BlockKind::Bullet { .. } => format!("{pad}- {}", cell(b)),
        BlockKind::Todo { checked, .. } => {
            let tick = if *checked { 'x' } else { ' ' };
            format!("{pad}- [{tick}] {}", cell(b))
        },
        BlockKind::Ordered { .. } => {
            counters.resize(counters.len().max(level), 0);
            counters.truncate(level);
            counters[level - 1] += 1;
            format!("{pad}{}. {}", counters[level - 1], cell(b))
        },
        BlockKind::Quote => cell(b)
            .split('\n')
            .map(|l| {
                if l.is_empty() {
                    ">".to_owned()
                } else {
                    format!("> {l}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => cell(b)
            .split('\n')
            .map(guard)
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn block(b: &EditBlock, counters: &mut Vec<usize>) -> String {
    match &b.kind {
        BlockKind::Code { language } => {
            let raw: String = b.cells.iter().map(|c| c.text.as_str()).collect();
            format!("```{}\n{raw}\n```", language.as_deref().unwrap_or_default())
        },
        BlockKind::Divider => "---".to_owned(),
        BlockKind::PageBreak => PAGE_BREAK.to_owned(),
        BlockKind::Image { alt } => format!("![{}]()", alt.as_deref().unwrap_or_default()),
        BlockKind::Opaque { label } => label.clone(),
        BlockKind::Row { .. } => row(&b.cells),
        _ => text_block(b, counters),
    }
}

const fn table_of(b: &EditBlock) -> Option<u64> {
    match b.kind {
        BlockKind::Row { table, .. } => Some(table.0),
        _ => None,
    }
}

fn joiner(previous: &EditBlock, b: &EditBlock) -> &'static str {
    let tight = (previous.kind.is_list() && b.kind.is_list())
        || (table_of(previous).is_some() && table_of(previous) == table_of(b));
    if tight { "\n" } else { "\n\n" }
}

#[must_use]
pub fn write_markdown(blocks: &[EditBlock]) -> String {
    let mut out = String::new();
    let mut counters = Vec::new();
    let mut previous: Option<&EditBlock> = None;
    for b in blocks {
        if let Some(p) = previous {
            out.push_str(joiner(p, b));
        }
        if !b.kind.is_list() {
            counters.clear();
        }
        out.push_str(&block(b, &mut counters));
        let opens_table = table_of(b).is_some() && previous.and_then(table_of) != table_of(b);
        if opens_table {
            out.push_str(&format!("\n|{}", " --- |".repeat(b.cells.len().max(1))));
        }
        previous = Some(b);
    }
    if out.is_empty() {
        return out;
    }
    out.push('\n');
    out
}
