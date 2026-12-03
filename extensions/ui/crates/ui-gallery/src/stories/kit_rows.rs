//! Rows that act: a data table whose rows are pressable, and list rows that
//! hand focus to the row pressed and keep a long title inside the row.

use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::table::{DataTable, TableColumn};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, text};

use crate::story::{Gallery, Story, page};

const LONG: &str = "A release note title long enough to run past a phone's width";

const fn pick(_: &mut Gallery, _: usize) {}

fn table(t: &Tokens) -> El {
    let columns = vec![
        TableColumn::new("region", "Region", false),
        TableColumn::new("revenue", "Revenue (USD)", true),
    ];
    let rows = [("North", "1200"), ("South", "860"), ("East", "990")]
        .iter()
        .map(|(a, b)| vec![(*a).to_owned(), (*b).to_owned()])
        .collect();
    page(
        t,
        DataTable::new("table", "Revenue by region")
            .columns(columns)
            .rows(rows)
            .selected(Some(1))
            .on_row_press(pick)
            .build(t),
    )
}

fn long(t: &Tokens) -> El {
    page(
        t,
        col().role("listbox").label("Sessions").child(
            ListRow::new("long", LONG)
                .subtitle("2 hours ago")
                .tall()
                .meta("12 MB")
                .trailing(text("12").key("trail"))
                .size_class(SizeClass::Compact)
                .on_press_focus(crate::story::ignore)
                .build(t),
        ),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "table/pressable",
        "Table, pressable rows",
        "table-row-1",
        "Rows that act: the selected row is the one tab stop, arrows rove, Enter and Space press.",
        |t, _| table(t)
    ),
    story!(
        "table/pressable-focus",
        "Table, pressable row, focus",
        "table-row-1",
        "The selected row holding keyboard focus after one Tab, ringed on its edge.",
        1,
        |t, _| table(t)
    ),
    story!(
        "list-row/long-compact",
        "List row, long title, compact",
        "long",
        "A phone row whose long title truncates; the meta and trailing parts stay in the row.",
        |t, _| long(t)
    ),
];
