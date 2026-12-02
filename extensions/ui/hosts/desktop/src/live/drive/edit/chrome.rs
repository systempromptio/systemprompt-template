//! The editor's chrome filled from the editor and the session: the caret
//! block's style and marks, the table it is in, undo and redo, the word
//! count, the saving state and the access; and the document written out as
//! the source view's blocks.

use systemprompt_ui_views::components::editor::{
    BlockKind, EditBlock, EditDoc, EditMark, Inline, MarkKind,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::editor::collab::{CollabLink, CollabMode, CollabNotice, CollabSession};
use systemprompt_ui_views::editor::{
    BlockStyle, DocSave, EditAccess, InlineMark, MarkSet, ReadReason, SourceBlock, SourceKind,
    SourceRun, TableSpot,
};

use super::DocEdit;

pub(super) const fn style_of(kind: &BlockKind) -> BlockStyle {
    match kind {
        BlockKind::Heading { level: 1 } => BlockStyle::Heading1,
        BlockKind::Heading { level: 2 } => BlockStyle::Heading2,
        BlockKind::Heading { .. } => BlockStyle::Heading3,
        BlockKind::Bullet { .. } | BlockKind::Todo { .. } => BlockStyle::Bulleted,
        BlockKind::Ordered { .. } => BlockStyle::Numbered,
        BlockKind::Quote => BlockStyle::Quote,
        BlockKind::Code { .. } => BlockStyle::Code,
        _ => BlockStyle::Paragraph,
    }
}

pub(super) const fn kind_of(style: BlockStyle) -> BlockKind {
    match style {
        BlockStyle::Paragraph => BlockKind::Paragraph,
        BlockStyle::Heading1 => BlockKind::Heading { level: 1 },
        BlockStyle::Heading2 => BlockKind::Heading { level: 2 },
        BlockStyle::Heading3 => BlockKind::Heading { level: 3 },
        BlockStyle::Bulleted => BlockKind::Bullet { level: 0 },
        BlockStyle::Numbered => BlockKind::Ordered { level: 0 },
        BlockStyle::Quote => BlockKind::Quote,
        BlockStyle::Code => BlockKind::Code { language: None },
    }
}

pub(super) const fn mark_of(mark: InlineMark) -> EditMark {
    match mark {
        InlineMark::Bold => EditMark::Bold,
        InlineMark::Italic => EditMark::Italic,
        InlineMark::Underline => EditMark::Underline,
        InlineMark::Strike => EditMark::Strike,
        InlineMark::Code => EditMark::Code,
    }
}

const fn kind_mark(mark: InlineMark) -> MarkKind {
    match mark {
        InlineMark::Bold => MarkKind::Bold,
        InlineMark::Italic => MarkKind::Italic,
        InlineMark::Underline => MarkKind::Underline,
        InlineMark::Strike => MarkKind::Strike,
        InlineMark::Code => MarkKind::Code,
    }
}

fn table_spot(doc: &EditDoc, block: &EditBlock) -> Option<TableSpot> {
    let BlockKind::Row { table, .. } = &block.kind else {
        return None;
    };
    let rows: Vec<&EditBlock> = doc
        .blocks()
        .iter()
        .filter(|b| matches!(&b.kind, BlockKind::Row { table: t, .. } if t == table))
        .collect();
    Some(TableSpot {
        rows: rows.len(),
        cols: block.cells.len(),
        header: rows
            .first()
            .is_some_and(|b| matches!(b.kind, BlockKind::Row { header: true, .. })),
    })
}

fn link_at(block: &EditBlock, cell: usize, at: usize) -> Option<String> {
    block
        .cells
        .get(cell)?
        .marks
        .iter()
        .find_map(|m| match &m.mark {
            EditMark::Link(href) if m.range.start <= at && at <= m.range.end => Some(href.clone()),
            _ => None,
        })
}

const fn save(notice: CollabNotice) -> DocSave {
    match notice {
        CollabNotice::Saving => DocSave::Saving,
        CollabNotice::Unsaved
        | CollabNotice::Contended
        | CollabNotice::CatchingUp
        | CollabNotice::Reconnecting
        | CollabNotice::Refused => DocSave::Unsaved,
        CollabNotice::Offline { waiting } => DocSave::Offline { queued: waiting },
        CollabNotice::AccessChanged => DocSave::AccessChanged,
        _ => DocSave::Saved,
    }
}

fn access(session: &CollabSession) -> EditAccess {
    if session.editable() {
        return EditAccess::Edit;
    }
    EditAccess::ReadOnly(match (session.link(), session.mode()) {
        (CollabLink::Revoked, _) => ReadReason::Revoked,
        (_, Some(CollabMode::Comment)) => ReadReason::CommentOnly,
        _ => ReadReason::ViewOnly,
    })
}

pub(super) fn fill(edit: &mut DocEdit, locale: Locale) {
    let doc = edit.editor.doc();
    let caret = doc.caret();
    let chrome = &mut edit.chrome;
    chrome.locale = locale;
    if let Some(block) = doc.blocks().get(caret.block) {
        chrome.style = style_of(&block.kind);
        chrome.table = table_spot(doc, block);
        chrome.link = link_at(block, caret.cell, caret.offset);
    }
    chrome.marks = InlineMark::ALL
        .into_iter()
        .filter(|m| doc.mark_active(kind_mark(*m)))
        .fold(MarkSet::default(), MarkSet::with);
    chrome.can_undo = doc.can_undo();
    chrome.can_redo = doc.can_redo();
    chrome.words = doc
        .blocks()
        .iter()
        .flat_map(|b| &b.cells)
        .map(|c| c.text.split_whitespace().count())
        .sum();
    if let Some(session) = edit.live.as_ref().map(|l| &l.session) {
        chrome.save = save(session.notice());
        chrome.access = access(session);
    }
}

// Why: a cell's text cut where its marks start or end, each run with the
// marks over it, so the source writes them as the rich view shows them.
fn runs(inline: &Inline) -> Vec<SourceRun> {
    let mut cuts: Vec<usize> = vec![0, inline.text.len()];
    cuts.extend(
        inline
            .marks
            .iter()
            .flat_map(|m| [m.range.start, m.range.end]),
    );
    cuts.retain(|c| *c <= inline.text.len() && inline.text.is_char_boundary(*c));
    cuts.sort_unstable();
    cuts.dedup();
    cuts.windows(2)
        .filter_map(|w| {
            let text = inline.text.get(w[0]..w[1])?.to_owned();
            let over = |m: &&systemprompt_ui_views::components::editor::MarkSpan| {
                m.range.start <= w[0] && w[1] <= m.range.end
            };
            let marks = InlineMark::ALL
                .into_iter()
                .filter(|k| {
                    inline
                        .marks
                        .iter()
                        .filter(over)
                        .any(|m| m.mark.kind() == kind_mark(*k))
                })
                .fold(MarkSet::default(), MarkSet::with);
            let link = inline
                .marks
                .iter()
                .filter(over)
                .find_map(|m| match &m.mark {
                    EditMark::Link(href) => Some(href.clone()),
                    _ => None,
                });
            Some(SourceRun { text, marks, link })
        })
        .collect()
}

const fn level(kind: &BlockKind) -> u8 {
    match kind {
        BlockKind::Bullet { level }
        | BlockKind::Ordered { level }
        | BlockKind::Todo { level, .. } => *level,
        _ => 0,
    }
}

fn source_kind(block: &EditBlock) -> SourceKind {
    match &block.kind {
        BlockKind::Divider => SourceKind::Divider,
        BlockKind::PageBreak => SourceKind::PageBreak,
        BlockKind::Image { alt } => SourceKind::Opaque {
            source: None,
            label: alt.clone().unwrap_or_default(),
        },
        BlockKind::Opaque { label } => SourceKind::Opaque {
            source: None,
            label: label.clone(),
        },
        kind => SourceKind::Text {
            style: style_of(kind),
            level: level(kind),
        },
    }
}

// Why: a table's rows are blocks of their own in the editor; the source
// writes each table as one block of its cells' text.
#[must_use]
pub(super) fn source_blocks(doc: &EditDoc) -> Vec<SourceBlock> {
    let mut out: Vec<SourceBlock> = Vec::new();
    let mut table = None;
    for block in doc.blocks() {
        if let BlockKind::Row { table: key, .. } = &block.kind {
            let cells = block.cells.iter().map(|c| c.text.clone()).collect();
            match out.last_mut() {
                Some(SourceBlock {
                    kind: SourceKind::Table(rows),
                    ..
                }) if table == Some(*key) => rows.push(cells),
                _ => out.push(SourceBlock {
                    kind: SourceKind::Table(vec![cells]),
                    runs: Vec::new(),
                }),
            }
            table = Some(*key);
            continue;
        }
        table = None;
        out.push(SourceBlock {
            kind: source_kind(block),
            runs: block.cells.first().map(runs).unwrap_or_default(),
        });
    }
    out
}
