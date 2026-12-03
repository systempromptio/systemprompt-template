//! A knowledge document's Markdown body as the editor kit's blocks.
//!
//! Headings, paragraphs, bulleted, numbered and todo lists by indent,
//! quotes, fenced code, dividers, page breaks and tables are blocks the
//! editor edits; any other line (an image, raw HTML) is kept whole as an
//! opaque block and written back as it was read, as is a leading front
//! matter block. `write_markdown` of `read_markdown` gives the same text
//! for Markdown in this canonical form.

mod inline;
mod write;

pub use inline::{read_inline, write_inline};
pub use write::write_markdown;

use systemprompt_ui_components::editor::{BlockKey, BlockKind, EditBlock, Inline};

pub(super) const TABLE_KEYS: u64 = 1 << 40;
pub(super) const PAGE_BREAK: &str = "<div style=\"page-break-after: always\"></div>";

struct Reader<'a> {
    lines: Vec<&'a str>,
    at: usize,
    blocks: Vec<EditBlock>,
    tables: u64,
}

impl<'a> Reader<'a> {
    fn push(&mut self, kind: BlockKind, cells: Vec<Inline>) {
        let key = BlockKey(self.blocks.len() as u64);
        self.blocks.push(EditBlock::new(key, kind, cells));
    }

    fn line(&self) -> &'a str {
        self.lines[self.at]
    }
}

fn heading(line: &str) -> Option<(u8, &str)> {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    let rest = line[hashes..].strip_prefix(' ')?;
    (1..=6).contains(&hashes).then_some((hashes as u8, rest))
}

fn ordered(line: &str) -> Option<&str> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    (digits > 0)
        .then(|| line[digits..].strip_prefix(". "))
        .flatten()
}

fn list_item(line: &str) -> Option<(BlockKind, &str)> {
    let indent = line.chars().take_while(|c| *c == ' ').count();
    let level = u8::try_from(indent / 2 + 1).unwrap_or(u8::MAX);
    let rest = &line[indent..];
    if let Some(text) = rest.strip_prefix("- [ ] ") {
        return Some((
            BlockKind::Todo {
                level,
                checked: false,
            },
            text,
        ));
    }
    if let Some(text) = rest.strip_prefix("- [x] ") {
        return Some((
            BlockKind::Todo {
                level,
                checked: true,
            },
            text,
        ));
    }
    if let Some(text) = rest.strip_prefix("- ").or_else(|| rest.strip_prefix("* ")) {
        return Some((BlockKind::Bullet { level }, text));
    }
    ordered(rest).map(|text| (BlockKind::Ordered { level }, text))
}

// Why: a fence opens with three backticks or three tildes (CommonMark)
// and closes with the same.
fn fence_mark(line: &str) -> Option<&'static str> {
    ["```", "~~~"].into_iter().find(|m| line.starts_with(m))
}

// Why: a leading `---` block of `key: value` lines is front matter, read
// by tools outside the editor; it is kept whole and written back as read.
fn front_matter(lines: &[&str]) -> Option<usize> {
    if lines.first() != Some(&"---") {
        return None;
    }
    let end = lines.iter().skip(1).position(|l| *l == "---")? + 1;
    let fields = &lines[1..end];
    let keyed = |l: &&str| l.trim().is_empty() || l.contains(':') || l.starts_with([' ', '-']);
    (!fields.is_empty() && fields.iter().all(keyed)).then_some(end + 1)
}

fn is_rule(line: &str) -> bool {
    matches!(line.trim(), "---" | "***" | "___")
}

fn is_separator(line: &str) -> bool {
    line.starts_with('|') && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

fn opaque(line: &str) -> bool {
    line.starts_with("![") || (line.starts_with('<') && !line.starts_with("<u>"))
}

// Why: a line that opens a block of its own ends the paragraph above it.
fn starts_block(line: &str) -> bool {
    line.trim().is_empty()
        || heading(line).is_some()
        || list_item(line).is_some()
        || line.starts_with('>')
        || fence_mark(line).is_some()
        || line.starts_with('|')
        || is_rule(line)
        || opaque(line)
}

pub(super) fn cells(line: &str) -> Vec<Inline> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner
        .strip_suffix('|')
        .filter(|s| !s.ends_with('\\'))
        .unwrap_or(inner);
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push('|');
                chars.next();
            },
            '|' => out.push(std::mem::take(&mut cell)),
            _ => cell.push(c),
        }
    }
    out.push(cell);
    out.iter().map(|c| read_inline(c.trim())).collect()
}

impl Reader<'_> {
    fn fence(&mut self, mark: &str) {
        let lang = self
            .line()
            .trim_start_matches(|c: char| mark.contains(c))
            .trim();
        let language = (!lang.is_empty()).then(|| lang.to_owned());
        self.at += 1;
        let mut body = Vec::new();
        while self.at < self.lines.len() && !self.line().starts_with(mark) {
            body.push(self.line());
            self.at += 1;
        }
        self.at += 1;
        self.push(
            BlockKind::Code { language },
            vec![Inline::plain(body.join("\n"))],
        );
    }

    fn table(&mut self) {
        self.tables += 1;
        let table = BlockKey(TABLE_KEYS | self.tables);
        let mut first = true;
        while self.at < self.lines.len() && self.line().starts_with('|') {
            if !is_separator(self.line()) || first {
                let row = cells(self.line());
                self.push(
                    BlockKind::Row {
                        table,
                        header: first,
                    },
                    row,
                );
                first = false;
            }
            self.at += 1;
        }
    }

    fn gather(&mut self, strip: fn(&str) -> Option<&str>) -> String {
        let mut text = Vec::new();
        while self.at < self.lines.len() {
            let Some(line) = strip(self.line()) else {
                break;
            };
            text.push(line);
            self.at += 1;
        }
        text.join("\n")
    }

    fn one(&mut self) {
        let line = self.line();
        if let Some((level, text)) = heading(line) {
            let cell = read_inline(text);
            self.at += 1;
            return self.push(BlockKind::Heading { level }, vec![cell]);
        }
        if let Some((kind, text)) = list_item(line) {
            let cell = read_inline(text);
            self.at += 1;
            return self.push(kind, vec![cell]);
        }
        if is_rule(line) || line == PAGE_BREAK || opaque(line) {
            let kind = match line {
                PAGE_BREAK => BlockKind::PageBreak,
                l if is_rule(l) => BlockKind::Divider,
                l => BlockKind::Opaque {
                    label: l.to_owned(),
                },
            };
            self.at += 1;
            return self.push(kind, Vec::new());
        }
        if line.starts_with('>') {
            let text = self.gather(|l| l.strip_prefix("> ").or_else(|| l.strip_prefix('>')));
            return self.push(BlockKind::Quote, vec![read_inline(&text)]);
        }
        let first = self.line();
        self.at += 1;
        let mut text = vec![first];
        while self.at < self.lines.len() && !starts_block(self.line()) {
            text.push(self.line());
            self.at += 1;
        }
        self.push(BlockKind::Paragraph, vec![read_inline(&text.join("\n"))]);
    }
}

#[must_use]
pub fn read_markdown(src: &str) -> Vec<EditBlock> {
    let mut r = Reader {
        lines: src.lines().collect(),
        at: 0,
        blocks: Vec::new(),
        tables: 0,
    };
    if let Some(count) = front_matter(&r.lines) {
        let label = r.lines[..count].join("\n");
        r.at = count;
        r.push(BlockKind::Opaque { label }, Vec::new());
    }
    while r.at < r.lines.len() {
        let line = r.line();
        if line.trim().is_empty() {
            r.at += 1;
        } else if let Some(mark) = fence_mark(line) {
            r.fence(mark);
        } else if line.starts_with('|') {
            r.table();
        } else {
            r.one();
        }
    }
    if r.blocks.is_empty() {
        r.push(BlockKind::Paragraph, vec![Inline::default()]);
    }
    r.blocks
}
