//! An inline table: the rows the section shows after its filter and sort,
//! in the kit's table view with a sortable header, a filter field above it
//! and the sort it holds said in words.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::table::{
    ColumnWidth, SortDirection, TableView, ViewColumn, ViewRow,
};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactIntent, ArtifactSay, Column, SortDir, Value, shown_rows,
};

use super::host::{ArtifactEdits, InlineHost};
use super::keys::{part_key, sort_key};
use super::strings::{self, InlineWords as W};
use super::{convert, look_key};

// Why: every column takes an equal share of the card's width.
const SHARE: f32 = 1.0;

pub(super) fn table<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    (columns, rows): (&[Column], &[Vec<Value>]),
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let look = &art.look;
    let shown = shown_rows(columns, rows, look);
    let mut out = col().key(part_key(base, "body")).w_full().gap(s.xs);
    if rows.len() > 1 && (look.expanded || size != SizeClass::Compact) {
        out = out.child(filter(t, locale, (art, base, edits), host));
    }
    if let Some(sorting) = &look.sort {
        if let Some(c) = columns.iter().find(|c| c.key == sorting.column) {
            let order = match sorting.dir {
                SortDir::Ascending => ArtifactSay::SortedAsc,
                SortDir::Descending => ArtifactSay::SortedDesc,
            };
            let said = strings::sorted_by(locale, &c.label, order.text(locale));
            out = out.child(
                typography::meta(t, size, said.clone())
                    .key(sort_key(base, &c.key))
                    .role("status")
                    .label(said),
            );
        }
    }
    if shown.is_empty() && !rows.is_empty() {
        let id = art.id.clone();
        let clear = ButtonProps::new(
            part_key(base, "clear"),
            ArtifactSay::ClearFilter.text(locale),
        )
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            host.go(state, ArtifactIntent::ClearFilter(id.clone()));
        })
        .min_h(crate::look::hit(t, size));
        return out.child(
            row()
                .key(part_key(base, "no-match"))
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(typography::meta(t, size, ArtifactSay::NoMatch.text(locale)))
                .child(clear),
        );
    }
    let view_columns = columns
        .iter()
        .map(|c| {
            let sorted = look
                .sort
                .as_ref()
                .filter(|o| o.column == c.key)
                .map(|o| match o.dir {
                    SortDir::Ascending => SortDirection::Ascending,
                    SortDir::Descending => SortDirection::Descending,
                });
            let column = ViewColumn::new(c.key.clone(), c.label.clone(), ColumnWidth::Flex(SHARE))
                .sorted(sorted);
            if c.numeric { column.numeric() } else { column }
        })
        .collect();
    let view_rows = shown
        .iter()
        .map(|r| {
            let cells: Vec<String> = r.cells.iter().map(|v| convert::cell(locale, v)).collect();
            let label = cells.first().cloned().unwrap_or_default();
            ViewRow::new(r.index.to_string(), label)
                .cells(cells.into_iter().map(Into::into).collect())
        })
        .collect();
    let id = art.id.clone();
    out.child(
        TableView::new(part_key(base, "table"), art.title.clone())
            .columns(view_columns)
            .rows(view_rows)
            .size_class(size)
            .locale(locale)
            .empty(ArtifactSay::Empty.text(locale))
            .on_sort(move |state: &mut S, column: &str| {
                let intent = ArtifactIntent::SortBy {
                    id: id.clone(),
                    column: column.to_owned(),
                };
                host.go(state, intent);
            })
            .build(t),
    )
}

fn filter<S: 'static>(
    t: &Tokens,
    locale: Locale,
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    host: InlineHost<S>,
) -> El {
    let key = part_key(base, "filter");
    let slot = look_key(&art.id, "filter");
    let edit = edits
        .get(&slot)
        .cloned()
        .unwrap_or_else(|| TextEdit::new(art.look.filter.clone()));
    let (lens, heard) = (slot.clone(), slot);
    let id = art.id.clone();
    TextFieldProps::new(key, ArtifactSay::Filter.text(locale))
        .placeholder(W::FilterHint.text(locale))
        .labelless()
        .view_with(
            t,
            &edit,
            move |state: &mut S| host.edit(state, &lens),
            move |input| {
                input.on_change(move |state: &mut S, _| {
                    let text = host.text(state, &heard);
                    host.go(
                        state,
                        ArtifactIntent::Filter {
                            id: id.clone(),
                            text,
                        },
                    );
                })
            },
        )
}
