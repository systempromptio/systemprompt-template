// A person's edit in place: what each edit does to a body.

use systemprompt_ui_sections::artifact::{
    ArtifactBody, EditFault, EditNote, EditOp, Shelf, Value, apply,
};

use super::{list, table, text};

fn ok(body: &ArtifactBody, op: &EditOp) -> (ArtifactBody, EditNote) {
    apply(body, op, &Shelf::default()).expect("the edit applies")
}

fn fault(body: &ArtifactBody, op: &EditOp) -> EditFault {
    apply(body, op, &Shelf::default()).expect_err("the edit is refused")
}

fn tick(index: usize, done: bool) -> EditOp {
    EditOp::Tick { index, done }
}

#[test]
fn list_edits_tick_rename_add_and_remove() {
    let (body, note) = ok(&list(true), &tick(1, true));
    assert_eq!(
        note,
        EditNote::Ticked {
            title: "Review".into()
        }
    );
    let (_, note) = ok(&body, &tick(1, false));
    assert_eq!(
        note,
        EditNote::Unticked {
            title: "Review".into()
        }
    );
    let rename = EditOp::RenameItem {
        index: 0,
        title: " Plan ".into(),
    };
    let (_, note) = ok(&list(false), &rename);
    assert_eq!(
        note,
        EditNote::Renamed {
            from: "Draft".into(),
            to: "Plan".into()
        }
    );
    let (body, _) = ok(
        &list(true),
        &EditOp::AddItem {
            title: "Tell".into(),
        },
    );
    let ArtifactBody::List { items } = &body else {
        panic!("a list")
    };
    assert_eq!(items.last().and_then(|item| item.done), Some(false));
    let (body, _) = ok(
        &list(false),
        &EditOp::AddItem {
            title: "Tell".into(),
        },
    );
    let ArtifactBody::List { items } = &body else {
        panic!("a list")
    };
    assert_eq!(items.last().and_then(|item| item.done), None);
    let (body, note) = ok(&list(false), &EditOp::RemoveItem { index: 2 });
    assert_eq!(
        note,
        EditNote::Removed {
            title: "Ship".into()
        }
    );
    assert!(matches!(body, ArtifactBody::List { items } if items.len() == 2));
}

#[test]
fn list_edits_refuse_what_does_not_fit() {
    assert_eq!(fault(&list(true), &tick(9, true)), EditFault::NoSuchItem(9));
    assert_eq!(fault(&list(true), &tick(0, true)), EditFault::Unchanged);
    assert_eq!(
        fault(&list(true), &EditOp::RemoveItem { index: 3 }),
        EditFault::NoSuchItem(3)
    );
    assert_eq!(
        fault(&list(true), &EditOp::AddItem { title: " ".into() }),
        EditFault::Unchanged
    );
    let same = EditOp::RenameItem {
        index: 0,
        title: "Draft".into(),
    };
    assert_eq!(fault(&list(true), &same), EditFault::Unchanged);
    assert_eq!(fault(&list(true), &EditOp::AddRow), EditFault::WrongKind);
}

#[test]
fn table_edits_set_cells_add_and_remove_rows() {
    let cell = |row, column: &str, value: &str| EditOp::SetCell {
        row,
        column: column.into(),
        value: Value::Text(value.into()),
    };
    let (body, note) = ok(&table(), &cell(1, "revenue", " 9.5 "));
    assert_eq!(
        note,
        EditNote::Cell {
            row: "us east".into(),
            column: "REVENUE".into(),
            value: "9.5".into()
        }
    );
    assert!(matches!(&body, ArtifactBody::Table { rows, .. } if rows[1][1] == Value::Number(9.5)));
    let (body, _) = ok(&table(), &cell(0, "revenue", ""));
    assert!(matches!(&body, ArtifactBody::Table { rows, .. } if rows[0][1] == Value::Empty));
    assert_eq!(
        fault(&table(), &cell(0, "revenue", "lots")),
        EditFault::NotANumber("lots".into())
    );
    assert_eq!(
        fault(&table(), &cell(9, "revenue", "1")),
        EditFault::NoSuchRow(9)
    );
    assert_eq!(
        fault(&table(), &cell(0, "nope", "1")),
        EditFault::NoSuchColumn("nope".into())
    );
    assert_eq!(
        fault(&table(), &cell(0, "revenue", "40")),
        EditFault::Unchanged
    );
    let (body, note) = ok(&table(), &EditOp::AddRow);
    assert_eq!(note, EditNote::RowAdded);
    assert!(
        matches!(&body, ArtifactBody::Table { rows, .. } if rows.len() == 5 && rows[4].len() == 2)
    );
    let (_, note) = ok(&table(), &EditOp::RemoveRow { row: 2 });
    assert_eq!(note, EditNote::RowRemoved { row: "APAC".into() });
    assert_eq!(
        fault(&table(), &EditOp::RemoveRow { row: 4 }),
        EditFault::NoSuchRow(4)
    );
}

#[test]
fn text_edits_set_the_markdown_and_restore_needs_a_held_version() {
    let set = |md: &str| EditOp::SetMarkdown {
        markdown: md.into(),
    };
    assert_eq!(ok(&text("a"), &set("b")), (text("b"), EditNote::Text));
    assert_eq!(fault(&text("a"), &set("a")), EditFault::Unchanged);
    assert_eq!(fault(&table(), &set("a")), EditFault::WrongKind);
    assert_eq!(
        fault(&text("a"), &EditOp::Restore { version: 2 }),
        EditFault::NotHeld(2)
    );
    let mut shelf = Shelf::default();
    shelf.keep(1, "t".into(), text("a"));
    let restore = EditOp::Restore { version: 1 };
    assert_eq!(
        apply(&text("a"), &restore, &shelf),
        Err(EditFault::Unchanged)
    );
    let restored = apply(&text("b"), &restore, &shelf);
    assert_eq!(restored, Ok((text("a"), EditNote::Restored { version: 1 })));
}
