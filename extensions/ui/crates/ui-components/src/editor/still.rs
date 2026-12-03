//! A block not holding the caret, drawn as selectable rich text.
//!
//! Its marks as spans (split at every mark boundary so they never overlap),
//! the selection's part highlighted, its list marker or todo box, and the
//! atoms (divider, page break, image, opaque block) by their words.

use std::ops::Range;

use super::commands::EditCommand;
use super::model::{BlockKind, EditBlock, EditDoc, EditMark, Inline};
use super::state::BlockEditor;
use super::strings::EditorWords;
use super::view::{EditorLens, cell_key, role};
use crate::checkbox::CheckboxProps;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::text::{Span, TextHighlight};
use crate::theme::rune::{El, col, el, rich, row, text};
use crate::typography::TextRole;

fn span_for(t: &Tokens, range: Range<usize>, on: &[&EditMark]) -> Span {
    let c = &t.kit.c;
    let mut span = Span::new(range.start, range.end);
    for mark in on {
        span = match mark {
            EditMark::Bold => span.bold(),
            EditMark::Italic => span.italic(),
            EditMark::Underline => span.underline(c.text_base),
            EditMark::Strike => span.color(c.text_faint),
            EditMark::Code => span.mono().bg(c.surface_weak, t.layout.space.xxs),
            EditMark::Link(_) => span.color(c.text_accent).underline(c.text_accent),
            EditMark::Mention(_) => span.color(c.text_accent).bold(),
        };
    }
    span
}

// Why: Rune's spans may not overlap, so the text is cut at every mark
// boundary and each piece carries every mark over it.
pub(crate) fn spans(t: &Tokens, inline: &Inline) -> Vec<Span> {
    let mut cuts: Vec<usize> = inline
        .marks
        .iter()
        .flat_map(|m| [m.range.start, m.range.end])
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    cuts.windows(2)
        .filter_map(|w| {
            let on: Vec<&EditMark> = inline
                .marks
                .iter()
                .filter(|m| m.range.start <= w[0] && m.range.end >= w[1])
                .map(|m| &m.mark)
                .collect();
            (!on.is_empty()).then(|| span_for(t, w[0]..w[1], &on))
        })
        .collect()
}

pub(crate) fn piece(
    t: &Tokens,
    id: &str,
    b: &EditBlock,
    cell: usize,
    sel: Option<Range<usize>>,
) -> El {
    let inline = &b.cells[cell];
    let r = role(&b.kind);
    let mut piece = rich(inline.text.clone(), spans(t, inline))
        .font(r.style(t, SizeClass::Regular))
        .color(r.ink(t))
        .key(cell_key(id, b.key, cell))
        .selectable(true)
        .wrap()
        .grow(1.0)
        .min_w(t.layout.space.none);
    if let Some(r) = sel.filter(|r| r.start < r.end) {
        piece = piece.text_highlight(TextHighlight::new(r, t.kit.selection()));
    }
    piece
}

pub(crate) fn ordinal(doc: &EditDoc, i: usize, level: u8) -> usize {
    let blocks = doc.blocks();
    let mut n = 1;
    let mut at = i;
    while at > 0 {
        at -= 1;
        match &blocks[at].kind {
            BlockKind::Ordered { level: l } if *l == level => n += 1,
            k if k.level().is_some_and(|l| l > level) => {},
            _ => break,
        }
    }
    n
}

fn word(locale: Locale, w: EditorWords) -> String {
    w.text(locale).to_owned()
}

// Why: what stands before a block's text: a list's bullet or number, a
// todo's box (pressed, it ticks), a quote's rule; nothing for the rest.
// `number` is an ordered item's place in its list, counted once per build.
pub(crate) fn marker<S: 'static>(
    t: &Tokens,
    ed: &BlockEditor,
    i: usize,
    number: Option<usize>,
    lens: EditorLens<S>,
) -> Option<El> {
    let locale = ed.locale;
    let b = &ed.doc.blocks()[i];
    let body = TextRole::Body.style(t, SizeClass::Regular);
    match &b.kind {
        BlockKind::Bullet { .. } => Some(text("\u{2022}").font(body).color(t.kit.c.text_muted)),
        BlockKind::Ordered { .. } => {
            number.map(|n| text(format!("{n}.")).font(body).color(t.kit.c.text_muted))
        },
        BlockKind::Todo { checked, .. } => {
            let key = b.key;
            let label = word(
                locale,
                if *checked {
                    EditorWords::Done
                } else {
                    EditorWords::Todo
                },
            );
            let ticked =
                CheckboxProps::new(format!("{}-todo-{}", ed.id, key.0), String::new(), *checked)
                    .view(t, move |s: &mut S| {
                        (lens.write)(s).command(&EditCommand::ToggleTodo(key));
                    })
                    .label(label);
            Some(ticked)
        },
        BlockKind::Quote => Some(
            el().w(t.layout.space.xxs)
                .h_full()
                .fill(t.kit.c.border_base),
        ),
        _ => None,
    }
}

pub(crate) fn indent(t: &Tokens, kind: &BlockKind) -> f32 {
    f32::from(kind.level().unwrap_or(1).saturating_sub(1)) * t.layout.space.lg
}

pub(crate) fn atom(t: &Tokens, locale: Locale, b: &EditBlock) -> El {
    let caption = TextRole::Caption.style(t, SizeClass::Regular);
    let say = |w: EditorWords, arg: (&'static str, &str)| w.say(locale, &[arg]);
    let line = || el().w_full().h(t.layout.hairline).fill(t.kit.c.border_base);
    match &b.kind {
        BlockKind::Divider => col()
            .w_full()
            .py(t.layout.space.sm)
            .child(line())
            .label(word(locale, EditorWords::Divider)),
        BlockKind::PageBreak => col().w_full().gap(t.layout.space.xxs).child(line()).child(
            text(word(locale, EditorWords::PageBreak))
                .font(caption)
                .color(t.kit.c.text_muted),
        ),
        BlockKind::Image { alt } => {
            let words = alt.as_deref().map_or_else(
                || word(locale, EditorWords::Image),
                |a| say(EditorWords::ImageAlt, ("alt", a)),
            );
            text(words).font(caption).color(t.kit.c.text_muted)
        },
        BlockKind::Opaque { label } => text(say(EditorWords::Opaque, ("label", label)))
            .font(caption)
            .color(t.kit.c.text_muted),
        _ => row(),
    }
}
