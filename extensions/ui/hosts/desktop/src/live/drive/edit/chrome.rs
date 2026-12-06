//! The editor's chrome filled from the editor and the session: the caret
//! block's style and marks, the table it is in, undo and redo, the word
//! count, the saving state and the access.

use systemprompt_drive::collab::session::{CollabLink, CollabMode, CollabSession, CollabStatus};
use systemprompt_ui_views::components::editor::{
    BlockKind, EditBlock, EditDoc, EditMark, MarkKind,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::editor::{
    BlockStyle, DocSave, EditAccess, InlineMark, MarkSet, ReadReason, TableSpot,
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

const fn save(notice: CollabStatus) -> DocSave {
    match notice {
        CollabStatus::Saving => DocSave::Saving,
        CollabStatus::Unsaved
        | CollabStatus::Contended
        | CollabStatus::CatchingUp
        | CollabStatus::Reconnecting
        | CollabStatus::Refused => DocSave::Unsaved,
        CollabStatus::Offline { waiting } => DocSave::Offline { queued: waiting },
        CollabStatus::AccessChanged => DocSave::AccessChanged,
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
        chrome.save = save(session.status());
        chrome.access = access(session);
    }
}
