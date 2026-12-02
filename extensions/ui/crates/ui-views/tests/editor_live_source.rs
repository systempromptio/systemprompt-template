//! The editor kit's document source over core's live replica: two adapters
//! converge through the updates they export, and an editor refreshes from
//! what arrives.

use systemprompt_drive::collab::LiveReplica;
use systemprompt_drive::collab::rich::LiveBlockKind;
use systemprompt_ui_components::editor::{
    BlockEditor, BlockKey, BlockKind, DocumentSource, EditBlock, EditMark, EditOp, Inline, MarkSpan,
};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_views::editor::LiveSource;

fn pair() -> (LiveSource, LiveSource) {
    let mut a = LiveReplica::open(&[], 1).unwrap_or_else(|e| panic!("open: {e}"));
    let id = a
        .insert_block(None, &LiveBlockKind::Paragraph)
        .unwrap_or_else(|e| panic!("block: {e}"));
    a.insert_text(&id, 0, "hello")
        .unwrap_or_else(|e| panic!("text: {e}"));
    let snapshot = a.snapshot().unwrap_or_else(|e| panic!("snapshot: {e}"));
    let b = LiveReplica::open(&snapshot, 2).unwrap_or_else(|e| panic!("open: {e}"));
    let mut a = LiveSource::new(a);
    let _sent = a.take_update();
    (a, LiveSource::new(b))
}

fn shape(source: &LiveSource) -> Vec<(BlockKind, Vec<Inline>)> {
    source
        .read_blocks()
        .into_iter()
        .map(|b| {
            let kind = match b.kind {
                BlockKind::Row { header, .. } => BlockKind::Row {
                    table: BlockKey(0),
                    header,
                },
                other => other,
            };
            (kind, b.cells)
        })
        .collect()
}

fn send(
    from: &mut LiveSource,
    to: &mut LiveSource,
) -> systemprompt_ui_components::editor::SourceChange {
    let update = from
        .take_update()
        .unwrap_or_else(|e| panic!("take: {e}"))
        .unwrap_or_else(|| panic!("an update"));
    to.receive(&update)
        .unwrap_or_else(|e| panic!("receive: {e}"))
}

fn bold_world() -> Inline {
    let mut text = Inline::plain(" world");
    text.marks.push(MarkSpan::new(1..6, EditMark::Bold));
    text
}

#[test]
fn two_adapters_converge_through_exported_updates() {
    let (mut a, mut b) = pair();
    let mut reader = BlockEditor::open("b", &b, Locale::En);
    let first = a.read_blocks()[0].key;
    let fresh = BlockKey(BlockKey::MINTED | 1);
    a.apply(&[
        EditOp::InsertText {
            block: first,
            cell: 0,
            at: 5,
            text: bold_world(),
        },
        EditOp::SplitBlock {
            block: first,
            at: 5,
            new: fresh,
            kind: BlockKind::Heading { level: 2 },
        },
    ])
    .unwrap_or_else(|e| panic!("apply: {e}"));
    let change = send(&mut a, &mut b);
    reader.refresh(&b, &change);
    let on_b = b.read_blocks()[0].key;
    b.apply(&[EditOp::InsertText {
        block: on_b,
        cell: 0,
        at: 0,
        text: Inline::plain("Say "),
    }])
    .unwrap_or_else(|e| panic!("apply: {e}"));
    let _change = send(&mut b, &mut a);
    assert_eq!(shape(&a), shape(&b));
    let blocks = a.read_blocks();
    let texts: Vec<String> = blocks.iter().map(EditBlock::plain).collect();
    assert_eq!(texts, ["Say hello", " world"]);
    assert_eq!(blocks[1].kind, BlockKind::Heading { level: 2 });
    assert_eq!(
        blocks[1].cells[0].marks,
        [MarkSpan::new(1..6, EditMark::Bold)]
    );
    let shown: Vec<String> = reader.doc().blocks().iter().map(EditBlock::plain).collect();
    assert_eq!(shown, ["hello", " world"]);
}

#[test]
fn a_table_row_the_editor_made_reaches_the_other_replica() {
    let (mut a, mut b) = pair();
    let first = a.read_blocks()[0].key;
    let table = BlockKey(BlockKey::MINTED | 7);
    let row = EditBlock::new(
        BlockKey(BlockKey::MINTED | 8),
        BlockKind::Row {
            table,
            header: false,
        },
        vec![Inline::plain("a1"), Inline::plain("b1")],
    );
    a.apply(&[EditOp::InsertBlock {
        after: Some(first),
        block: row,
    }])
    .unwrap_or_else(|e| panic!("apply: {e}"));
    let _change = send(&mut a, &mut b);
    assert_eq!(shape(&a), shape(&b));
    let rows: Vec<String> = b
        .read_blocks()
        .iter()
        .skip(1)
        .map(EditBlock::plain)
        .collect();
    assert_eq!(rows, ["a1\tb1"]);
}
