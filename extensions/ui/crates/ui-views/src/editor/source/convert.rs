//! Between core's live blocks, kinds and marks and the editor kit's.

use systemprompt_drive::collab::rich::{
    LiveBlock, LiveBlockKind, LiveMark, LiveMarkKey, LiveRow, LiveRun, OpaqueLabel,
};
use systemprompt_ui_components::editor::{
    BlockKey, BlockKind, EditBlock, EditMark, Inline, MarkKind, MarkSpan,
};

pub(super) fn inline(runs: &[LiveRun]) -> Inline {
    let mut out = Inline::default();
    for run in runs {
        let start = out.text.len();
        out.text.push_str(&run.text);
        let range = start..out.text.len();
        let m = &run.marks;
        let flags = [
            (m.bold, EditMark::Bold),
            (m.italic, EditMark::Italic),
            (m.underline, EditMark::Underline),
            (m.strike, EditMark::Strike),
            (m.code, EditMark::Code),
        ];
        for (on, mark) in flags {
            if on && !range.is_empty() {
                out.add_mark(range.clone(), mark);
            }
        }
        if let Some(href) = m.link.as_ref().filter(|_| !range.is_empty()) {
            out.add_mark(range.clone(), EditMark::Link(href.clone()));
        }
    }
    out
}

pub(super) fn kind(live: &LiveBlockKind) -> BlockKind {
    match live {
        LiveBlockKind::Paragraph | LiveBlockKind::Table => BlockKind::Paragraph,
        LiveBlockKind::Heading { level } => BlockKind::Heading { level: *level },
        LiveBlockKind::ListItem {
            level,
            ordered,
            checked,
        } => match (checked, ordered) {
            (Some(checked), _) => BlockKind::Todo {
                level: *level,
                checked: *checked,
            },
            (None, true) => BlockKind::Ordered { level: *level },
            (None, false) => BlockKind::Bullet { level: *level },
        },
        LiveBlockKind::Quote => BlockKind::Quote,
        LiveBlockKind::Code { language } => BlockKind::Code {
            language: language.clone(),
        },
        LiveBlockKind::Divider => BlockKind::Divider,
        LiveBlockKind::PageBreak => BlockKind::PageBreak,
        LiveBlockKind::Opaque(opaque) => match &opaque.label {
            OpaqueLabel::Image { alt, .. } => BlockKind::Image { alt: alt.clone() },
            OpaqueLabel::Table { .. } | OpaqueLabel::Other => BlockKind::Opaque {
                label: String::new(),
            },
        },
    }
}

// Why: a row, an image and an opaque block have no live kind the replica
// writes; the caller skips the edit.
pub(super) fn live_kind(kind: &BlockKind) -> Option<LiveBlockKind> {
    let list = |level: u8, ordered, checked| LiveBlockKind::ListItem {
        level,
        ordered,
        checked,
    };
    Some(match kind {
        BlockKind::Paragraph => LiveBlockKind::Paragraph,
        BlockKind::Heading { level } => LiveBlockKind::Heading { level: *level },
        BlockKind::Bullet { level } => list(*level, false, None),
        BlockKind::Ordered { level } => list(*level, true, None),
        BlockKind::Todo { level, checked } => list(*level, false, Some(*checked)),
        BlockKind::Quote => LiveBlockKind::Quote,
        BlockKind::Code { language } => LiveBlockKind::Code {
            language: language.clone(),
        },
        BlockKind::Divider => LiveBlockKind::Divider,
        BlockKind::PageBreak => LiveBlockKind::PageBreak,
        BlockKind::Row { .. } | BlockKind::Image { .. } | BlockKind::Opaque { .. } => return None,
    })
}

pub(super) fn live_mark(mark: &EditMark) -> Option<LiveMark> {
    Some(match mark {
        EditMark::Bold => LiveMark::Bold,
        EditMark::Italic => LiveMark::Italic,
        EditMark::Underline => LiveMark::Underline,
        EditMark::Strike => LiveMark::Strike,
        EditMark::Code => LiveMark::Code,
        EditMark::Link(href) => LiveMark::Link(href.clone()),
        EditMark::Mention(_) => return None,
    })
}

pub(super) const fn live_key(kind: MarkKind) -> Option<LiveMarkKey> {
    Some(match kind {
        MarkKind::Bold => LiveMarkKey::Bold,
        MarkKind::Italic => LiveMarkKey::Italic,
        MarkKind::Underline => LiveMarkKey::Underline,
        MarkKind::Strike => LiveMarkKey::Strike,
        MarkKind::Code => LiveMarkKey::Code,
        MarkKind::Link => LiveMarkKey::Link,
        MarkKind::Mention => return None,
    })
}

pub(super) fn block(key: BlockKey, live: &LiveBlock) -> EditBlock {
    EditBlock::new(key, kind(&live.kind), vec![inline(&live.runs)])
}

pub(super) fn row(key: BlockKey, table: BlockKey, header: bool, live: &LiveRow) -> EditBlock {
    let cells = live
        .cells
        .iter()
        .map(|c| {
            c.blocks
                .first()
                .map_or_else(Inline::default, |b| inline(&b.runs))
        })
        .collect();
    EditBlock::new(key, BlockKind::Row { table, header }, cells)
}

// Why: the kit counts bytes, the replica counts characters.
pub(super) fn chars(text: &str, byte: usize) -> usize {
    text.get(..byte.min(text.len()))
        .map_or_else(|| text.chars().count(), |s| s.chars().count())
}

pub(super) fn spans(text: &Inline) -> impl Iterator<Item = &MarkSpan> {
    text.marks.iter()
}
