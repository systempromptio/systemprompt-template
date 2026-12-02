//! The edits the block editor makes most, carried by the live source to
//! another replica: joining two blocks, deleting text and a block, adding
//! and removing a column, a row added to a table that already exists, and a
//! new table's header row.

use systemprompt_drive::collab::LiveReplica;
use systemprompt_drive::collab::rich::LiveBlockKind;
use systemprompt_ui_components::editor::{
    BlockKey, BlockKind, DocumentSource, EditBlock, EditOp, Inline,
};
use systemprompt_ui_views::editor::LiveSource;

fn pair() -> (LiveSource, LiveSource) {
    let mut a = LiveReplica::open(&[], 1).unwrap_or_else(|e| panic!("open: {e}"));
    let first = a
        .insert_block(None, &LiveBlockKind::Paragraph)
        .unwrap_or_else(|e| panic!("block: {e}"));
    a.insert_text(&first, 0, "hello")
        .unwrap_or_else(|e| panic!("text: {e}"));
    let second = a
        .insert_block(Some(&first), &LiveBlockKind::Paragraph)
        .unwrap_or_else(|e| panic!("block: {e}"));
    a.insert_text(&second, 0, " world")
        .unwrap_or_else(|e| panic!("text: {e}"));
    let snapshot = a.snapshot().unwrap_or_else(|e| panic!("snapshot: {e}"));
    let b = LiveReplica::open(&snapshot, 2).unwrap_or_else(|e| panic!("open: {e}"));
    let mut a = LiveSource::new(a);
    let _sent = a.take_update();
    (a, LiveSource::new(b))
}

fn send(from: &mut LiveSource, to: &mut LiveSource) {
    let update = from
        .take_update()
        .unwrap_or_else(|e| panic!("take: {e}"))
        .unwrap_or_else(|| panic!("an update"));
    to.receive(&update)
        .unwrap_or_else(|e| panic!("receive: {e}"));
}

fn apply(source: &mut LiveSource, ops: &[EditOp]) {
    source.apply(ops).unwrap_or_else(|e| panic!("apply: {e}"));
}

fn texts(source: &LiveSource) -> Vec<String> {
    source.read_blocks().iter().map(EditBlock::plain).collect()
}

fn keys(source: &LiveSource) -> Vec<BlockKey> {
    source.read_blocks().iter().map(|b| b.key).collect()
}

// Why: a two-by-two table after the first block, made on `a` and sent.
fn with_table(a: &mut LiveSource, b: &mut LiveSource) -> BlockKey {
    let first = keys(a)[0];
    let table = BlockKey(BlockKey::MINTED | 7);
    let row = |n: u64, header, text: [&str; 2]| {
        EditBlock::new(
            BlockKey(BlockKey::MINTED | n),
            BlockKind::Row { table, header },
            text.iter().map(|t| Inline::plain(*t)).collect(),
        )
    };
    apply(
        a,
        &[
            EditOp::InsertBlock {
                after: Some(first),
                block: row(8, true, ["a1", "b1"]),
            },
            EditOp::InsertBlock {
                after: Some(BlockKey(BlockKey::MINTED | 8)),
                block: row(9, false, ["a2", "b2"]),
            },
        ],
    );
    send(a, b);
    table
}

#[test]
fn joining_two_blocks_reaches_the_other_replica() {
    let (mut a, mut b) = pair();
    let k = keys(&a);
    apply(
        &mut a,
        &[EditOp::JoinBlocks {
            block: k[0],
            next: k[1],
        }],
    );
    send(&mut a, &mut b);
    assert_eq!(texts(&b), ["hello world"]);
    assert_eq!(texts(&a), texts(&b));
}

#[test]
fn deleting_text_and_a_block_reaches_the_other_replica() {
    let (mut a, mut b) = pair();
    let k = keys(&a);
    let second = a.read_blocks()[1].clone();
    apply(
        &mut a,
        &[
            EditOp::DeleteText {
                block: k[0],
                cell: 0,
                range: 1..3,
                removed: Inline::plain("el"),
            },
            EditOp::DeleteBlock {
                after: Some(k[0]),
                block: second,
            },
        ],
    );
    send(&mut a, &mut b);
    assert_eq!(texts(&b), ["hlo"]);
}

#[test]
fn a_new_table_keeps_its_header_row() {
    let (mut a, mut b) = pair();
    with_table(&mut a, &mut b);
    let rows: Vec<bool> = b
        .read_blocks()
        .iter()
        .filter_map(|r| match r.kind {
            BlockKind::Row { header, .. } => Some(header),
            _ => None,
        })
        .collect();
    assert_eq!(rows, [true, false]);
}

#[test]
fn a_row_added_to_a_table_that_exists_reaches_the_other_replica() {
    let (mut a, mut b) = pair();
    with_table(&mut a, &mut b);
    let rows: Vec<EditBlock> = b
        .read_blocks()
        .into_iter()
        .filter(|r| r.kind.is_row())
        .collect();
    let BlockKind::Row { table, .. } = rows[0].kind else {
        panic!("a row");
    };
    let fresh = EditBlock::new(
        BlockKey(BlockKey::MINTED | 3),
        BlockKind::Row {
            table,
            header: false,
        },
        vec![Inline::plain("x"), Inline::plain("y")],
    );
    apply(
        &mut b,
        &[EditOp::InsertBlock {
            after: Some(rows[0].key),
            block: fresh,
        }],
    );
    send(&mut b, &mut a);
    let on_a: Vec<String> = texts(&a).into_iter().filter(|t| t.contains('\t')).collect();
    assert_eq!(on_a, ["a1\tb1", "x\ty", "a2\tb2"]);
    assert_eq!(texts(&a), texts(&b));
}

#[test]
fn adding_and_removing_a_column_reaches_the_other_replica() {
    let (mut a, mut b) = pair();
    let table = with_table(&mut a, &mut b);
    apply(&mut a, &[EditOp::InsertColumn { table, at: 1 }]);
    send(&mut a, &mut b);
    let widths: Vec<usize> = b
        .read_blocks()
        .iter()
        .filter(|r| r.kind.is_row())
        .map(|r| r.cells.len())
        .collect();
    assert_eq!(widths, [3, 3]);
    apply(&mut a, &[EditOp::DeleteColumn { table, at: 0 }]);
    send(&mut a, &mut b);
    let rows: Vec<String> = texts(&b).into_iter().filter(|t| t.contains('\t')).collect();
    assert_eq!(rows, ["\tb1", "\tb2"]);
    assert_eq!(texts(&a), texts(&b));
}
