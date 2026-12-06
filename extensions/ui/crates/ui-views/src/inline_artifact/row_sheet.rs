//! The row sheet: one field per column for a table row, opened by Edit row.
//! It is how a Compact table is edited, where a cell is too small to type
//! in. Save sends one cell edit per changed field, which the section folds
//! into one write; Cancel leaves the row as it was. Add row sits under the
//! table.

use systemprompt_artifact_wire::Column;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::artifact::{Artifact, ArtifactIntent, ArtifactSay, EditOp, Value};
use systemprompt_ui_sections::row::RowRef;

use super::body::button;
use super::host::{ArtifactEdits, InlineHost};
use super::keys::{part_key, remove_row_key};
use super::{convert, look_key};

#[must_use]
pub(super) fn slot(id: &RowRef, row: usize, column: &str) -> String {
    look_key(id, &format!("row-{row}-{column}"))
}

fn save_button<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base): (&Artifact, &str),
    (index, was): (usize, Vec<(String, String, String)>),
    host: InlineHost<S>,
) -> El {
    let id = art.id.clone();
    button(
        t,
        size,
        (part_key(base, "save"), ArtifactSay::Save.text(locale)),
        true,
        move |state: &mut S| {
            let mut changed = false;
            for (column, at, typed) in &was {
                let now = host.text(state, at);
                if now == *typed {
                    continue;
                }
                changed = true;
                let op = EditOp::SetCell {
                    row: index,
                    column: column.clone(),
                    value: Value::Text(now),
                };
                host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
            }
            if !changed {
                host.go(state, ArtifactIntent::CancelEdit(id.clone()));
            }
        },
    )
}

pub(super) fn sheet<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    (columns, cells, index): (&[Column], &[Value], usize),
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let key = part_key(base, "row-sheet");
    let heading = ArtifactSay::EditRow.text(locale);
    let mut out = col()
        .key(key.clone())
        .role("group")
        .label(heading)
        .w_full()
        .gap(s.sm)
        .padding(s.sm)
        .radius(t.layout.control_radius)
        .fill(surface::fill(t, Elevation::Raised))
        .child(typography::item_title(t, size, heading));
    let mut was = Vec::with_capacity(columns.len());
    for (c, column) in columns.iter().enumerate() {
        let typed = cells.get(c).map(convert::typed).unwrap_or_default();
        let at = slot(&art.id, index, &column.key);
        let edit = edits
            .get(&at)
            .cloned()
            .unwrap_or_else(|| TextEdit::new(typed.clone()));
        let lens = at.clone();
        out = out.child(
            TextFieldProps::new(format!("{key}-{}", column.key), column.label.clone()).view(
                t,
                &edit,
                move |state: &mut S| host.edit(state, &lens),
            ),
        );
        was.push((column.key.clone(), at, typed));
    }
    let save = save_button(t, (locale, size), (art, base), (index, was), host);
    let id = art.id.clone();
    let cancel = button(
        t,
        size,
        (part_key(base, "cancel"), ArtifactSay::Cancel.text(locale)),
        true,
        move |state: &mut S| host.go(state, ArtifactIntent::CancelEdit(id.clone())),
    );
    let id = art.id.clone();
    let remove = button(
        t,
        size,
        (
            format!("{}-sheet", remove_row_key(base, index)),
            ArtifactSay::RemoveRow.text(locale),
        ),
        true,
        move |state: &mut S| {
            let op = EditOp::RemoveRow { row: index };
            host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
        },
    );
    out.child(
        row()
            .w_full()
            .gap(s.xs)
            .flex_wrap()
            .child(save)
            .child(cancel)
            .child(remove),
    )
}

pub(super) fn add_row<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base): (&Artifact, &str),
    host: InlineHost<S>,
) -> El {
    let id = art.id.clone();
    button(
        t,
        size,
        (part_key(base, "add-row"), ArtifactSay::AddRow.text(locale)),
        true,
        move |state: &mut S| {
            let op = EditOp::AddRow;
            host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
        },
    )
}
