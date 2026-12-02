//! The table tools, shown while the caret is in a table: add and remove a
//! row or a column, and whether the first row is the header.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use super::model::EditorChrome;
use super::toolbar::{toggled, tool};
use super::words::ChromeWords as W;
use super::{EditorIntent, Send};

pub(super) const TABLE_KEY: &str = "editor-table-tools";

pub(super) fn tools<S: 'static>(
    t: &Tokens,
    c: &EditorChrome,
    size: SizeClass,
    send: Send<S>,
) -> Option<El> {
    let spot = c
        .table
        .filter(|_| c.access.editable() && c.source.is_none())?;
    let locale = c.locale;
    let ghost = toggled(false);
    let buttons = [
        (
            "table-add-row",
            W::AddRow,
            ghost,
            false,
            EditorIntent::AddRow,
        ),
        (
            "table-remove-row",
            W::RemoveRow,
            ghost,
            spot.rows <= 1,
            EditorIntent::RemoveRow,
        ),
        (
            "table-add-column",
            W::AddColumn,
            ghost,
            false,
            EditorIntent::AddColumn,
        ),
        (
            "table-remove-column",
            W::RemoveColumn,
            ghost,
            spot.cols <= 1,
            EditorIntent::RemoveColumn,
        ),
        (
            "table-header-row",
            W::HeaderRow,
            toggled(spot.header),
            false,
            EditorIntent::ToggleHeaderRow,
        ),
    ];
    Some(
        row()
            .key(TABLE_KEY)
            .role("toolbar")
            .label(W::TableTools.text(locale))
            .w_full()
            .px(t.layout.space.md)
            .gap(t.layout.space.xs)
            .center_y()
            .children(buttons.into_iter().map(|(key, word, kind, off, intent)| {
                tool(
                    t,
                    (key, word.text(locale), kind),
                    (off, size),
                    (send, intent),
                )
            })),
    )
}
