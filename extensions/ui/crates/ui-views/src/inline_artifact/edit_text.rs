//! The head's Edit and a text artifact in edit: its markdown in a
//! multi-line field seeded when Edit was pressed, with Save and Cancel under
//! it. Save sends the whole markdown as one edit; Cancel leaves the body as
//! it was. On a list Edit opens the first item, on a table the first cell
//! (the first row's sheet at Compact).

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::{AreaDraft, TextAreaProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactBody, ArtifactIntent, ArtifactSay, EditOp, EditTarget, editable_now,
};

use super::body::button;
use super::edit_table::cell_slot;
use super::host::{ArtifactEdits, InlineHost};
use super::keys::part_key;
use super::row_sheet::slot as row_slot;
use super::strings::InlineWords as W;
use super::{convert, look_key};

// Why: the field opens at a paragraph's height and grows with the text to
// a screen's worth before it scrolls.
const AREA_ROWS: (usize, usize) = (6, 24);

pub(super) fn area<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    markdown: &str,
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let slot = look_key(&art.id, "markdown");
    let text = edits
        .get(&slot)
        .cloned()
        .unwrap_or_else(|| TextEdit::new(markdown.to_owned()));
    let lens = slot.clone();
    let field = TextAreaProps::new(
        part_key(base, "markdown-input"),
        W::MarkdownField.text(locale),
    )
    .grow(AREA_ROWS.0, AREA_ROWS.1)
    .view_with::<S, _>(
        t,
        &t.kit,
        AreaDraft::new::<S>(&text, move |state: &mut S| host.edit(state, &lens)),
        |area| area,
    );
    let (id, heard) = (art.id.clone(), slot);
    let save = button(
        t,
        size,
        (part_key(base, "save"), ArtifactSay::Save.text(locale)),
        true,
        move |state: &mut S| {
            let markdown = host.text(state, &heard);
            let op = EditOp::SetMarkdown { markdown };
            host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
        },
    );
    let id = art.id.clone();
    let cancel = button(
        t,
        size,
        (part_key(base, "cancel"), ArtifactSay::Cancel.text(locale)),
        true,
        move |state: &mut S| host.go(state, ArtifactIntent::CancelEdit(id.clone())),
    );
    col()
        .key(part_key(base, "body"))
        .w_full()
        .gap(s.xs)
        .child(field)
        .child(row().w_full().gap(s.xs).child(save).child(cancel))
}

// Why: what Edit opens, with the draft it seeds; none for a kind that
// cannot be edited, an empty list or table, or a body not yet read.
fn first(art: &Artifact, size: SizeClass) -> Option<(EditTarget, Vec<(String, String)>)> {
    let body = art.body.as_ref()?;
    match body {
        ArtifactBody::Text { markdown } => Some((
            EditTarget::Markdown,
            vec![(look_key(&art.id, "markdown"), markdown.clone())],
        )),
        ArtifactBody::List { items } => items.first().map(|item| {
            let seed = (look_key(&art.id, "item-0"), item.title.clone());
            (EditTarget::Item { index: 0 }, vec![seed])
        }),
        ArtifactBody::Table { columns, rows } => {
            let cells = rows.first()?;
            if size == SizeClass::Compact {
                let seeds = columns
                    .iter()
                    .zip(cells)
                    .map(|(c, v)| (row_slot(&art.id, 0, &c.key), convert::typed(v)))
                    .collect();
                return Some((EditTarget::Row { row: 0 }, seeds));
            }
            let column = columns.first()?;
            let seed = cells.first().map(convert::typed).unwrap_or_default();
            let target = EditTarget::Cell {
                row: 0,
                column: column.key.clone(),
            };
            Some((target, vec![(cell_slot(&art.id, 0, &column.key), seed)]))
        },
        _ => None,
    }
}

pub(super) fn edit_button<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, latest): (&Artifact, &str, bool),
    host: InlineHost<S>,
) -> El {
    let look = &art.look;
    let opens = first(art, size).filter(|_| {
        latest && editable_now(art) && look.edit.open.is_none() && look.preview.is_none()
    });
    let enabled = opens.is_some();
    let id = art.id.clone();
    button(
        t,
        size,
        (part_key(base, "edit"), ArtifactSay::Edit.text(locale)),
        enabled,
        move |state: &mut S| {
            let Some((target, seeds)) = &opens else {
                return;
            };
            for (slot, seed) in seeds {
                *host.edit(state, slot) = TextEdit::new(seed.clone());
            }
            let target = target.clone();
            host.go(
                state,
                ArtifactIntent::BeginEdit {
                    id: id.clone(),
                    target,
                },
            );
        },
    )
}
