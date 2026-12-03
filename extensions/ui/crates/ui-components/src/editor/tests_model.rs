//! The model without a runtime.
//!
//! Edits, marks kept through them, undo and redo across blocks, tables,
//! motion, the clipboard, and the operation stream replayed on a second copy
//! giving the same document.

use super::fixture::{BLOCKS, fifty_pages, paragraphs, run, words};
use super::model::{
    BlockKey, BlockKind, CaretMove, DocPos, EditBlock, EditDoc, EditMark, Inline, MarkKind,
    MarkSpan,
};

pub(super) fn texts(d: &EditDoc) -> Vec<String> {
    d.blocks().iter().map(EditBlock::plain).collect()
}

pub(super) const fn at(block: usize, offset: usize) -> DocPos {
    DocPos {
        block,
        cell: 0,
        offset,
    }
}

// Why: the stream is lossless when a copy that only ever sees the
// operations ends up equal to the editor's own.
fn mirrored(start: &EditDoc, d: &mut EditDoc) {
    let mut copy = start.clone();
    for op in d.take_ops() {
        assert!(copy.apply(&op).is_some(), "{op:?}");
    }
    assert_eq!(texts(&copy), texts(d));
    let marks = |x: &EditDoc| {
        x.blocks()
            .iter()
            .map(|b| b.cells.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(marks(&copy), marks(d));
}

#[test]
fn the_fixture_is_fifty_pages() {
    let d = fifty_pages();
    assert_eq!(d.blocks().len(), BLOCKS);
    let n = words(&d);
    assert!((24_000..=26_000).contains(&n), "{n} words");
    assert!(
        d.blocks()
            .iter()
            .any(|b| b.kind.is_row() && b.cells.len() == 3)
    );
}

#[test]
fn typing_inside_a_bold_run_keeps_it_bold_and_a_link_does_not_grow_at_its_end() {
    let mut i = Inline {
        text: "bold link".into(),
        marks: vec![
            MarkSpan::new(run(0, 4), EditMark::Bold),
            MarkSpan::new(run(5, 9), EditMark::Link("https://a.b".into())),
        ],
    };
    i.insert(2, "XY", &[]);
    i.insert(11, "!", &[]);
    assert_eq!(i.text, "boXYld link!");
    assert_eq!(i.marks[0], MarkSpan::new(run(0, 6), EditMark::Bold));
    assert_eq!(i.marks[1].range, run(7, 11));
}

#[test]
fn return_splits_marks_and_a_heading_continues_as_a_paragraph_and_undo_joins() {
    let mut d = EditDoc::new(vec![EditBlock::new(
        BlockKey(0),
        BlockKind::Heading { level: 1 },
        vec![Inline {
            text: "one two".into(),
            marks: vec![MarkSpan::new(run(2, 6), EditMark::Bold)],
        }],
    )]);
    let start = d.clone();
    d.place(at(0, 4), false);
    d.enter();
    assert_eq!(texts(&d), ["one ", "two"]);
    assert_eq!(d.blocks()[1].kind, BlockKind::Paragraph);
    assert_eq!(d.blocks()[1].cells[0].marks[0].range, run(0, 2));
    assert_eq!(d.caret(), at(1, 0));
    mirrored(&start, &mut d);
    assert!(d.undo());
    assert_eq!(texts(&d), ["one two"]);
    assert_eq!(d.caret(), at(0, 4));
    assert!(d.redo());
    assert_eq!(texts(&d), ["one ", "two"]);
}

#[test]
fn undo_survives_moving_between_blocks_and_groups_typing_by_word() {
    let mut d = paragraphs(&["aaa", "bbb"]);
    d.place(at(0, 3), false);
    for c in ["x", "y", " ", "z"] {
        d.type_text(c);
    }
    d.move_caret(CaretMove::Down, false);
    d.type_text("Q");
    assert_eq!(
        texts(&d),
        ["aaaxy z", "bbbQ"],
        "Down keeps the offset, clamped"
    );
    assert!(d.undo());
    assert_eq!(texts(&d), ["aaaxy z", "bbb"]);
    assert!(d.undo());
    assert_eq!(texts(&d), ["aaaxy ", "bbb"]);
    assert!(d.undo());
    assert_eq!(texts(&d), ["aaa", "bbb"]);
    assert!(!d.undo());
    assert!(d.redo() && d.redo() && d.redo());
    assert_eq!(texts(&d), ["aaaxy z", "bbbQ"]);
}

#[test]
fn a_selection_across_blocks_is_cut_joined_and_undone_whole() {
    let mut d = paragraphs(&["first block", "second", "third block"]);
    let start = d.clone();
    d.place(at(0, 5), false);
    d.place(at(2, 5), true);
    assert_eq!(d.selected_text(), " block\nsecond\nthird");
    d.type_text("!");
    assert_eq!(texts(&d), ["first! block"]);
    mirrored(&start, &mut d);
    d.undo();
    assert_eq!(texts(&d), ["first block", "second", "third block"]);
}

#[test]
fn backspace_at_a_list_start_outdents_then_unwraps_then_joins() {
    let mut d = paragraphs(&["above", "item"]);
    d.place(at(1, 0), false);
    assert!(d.set_kind(&BlockKind::Bullet { level: 2 }));
    d.backspace();
    assert_eq!(d.blocks()[1].kind, BlockKind::Bullet { level: 1 });
    d.backspace();
    assert_eq!(d.blocks()[1].kind, BlockKind::Paragraph);
    d.backspace();
    assert_eq!(texts(&d), ["aboveitem"]);
    assert_eq!(d.caret(), at(0, 5));
    d.delete_forward();
    assert_eq!(texts(&d), ["abovetem"]);
    d.move_caret(CaretMove::BlockEnd, false);
    d.delete_forward();
    assert_eq!(
        texts(&d),
        ["abovetem"],
        "Delete at the document's end does nothing"
    );
}

#[test]
fn outdenting_a_top_level_item_takes_the_key_and_makes_no_undo_step() {
    let mut d = paragraphs(&["item"]);
    assert!(d.set_kind(&BlockKind::Bullet { level: 1 }));
    assert!(d.indent(-1));
    assert_eq!(d.blocks()[0].kind, BlockKind::Bullet { level: 1 });
    assert!(d.undo());
    assert_eq!(d.blocks()[0].kind, BlockKind::Paragraph);
    assert!(!d.undo());
}

#[test]
fn marks_toggle_over_a_selection_across_blocks_and_undo_restores_them() {
    let mut d = paragraphs(&["alpha", "beta"]);
    let start = d.clone();
    d.place(at(0, 2), false);
    d.place(at(1, 2), true);
    assert!(d.toggle_mark(&EditMark::Italic));
    assert!(d.mark_active(MarkKind::Italic));
    assert!(d.toggle_mark(&EditMark::Italic));
    assert!(!d.mark_active(MarkKind::Italic));
    d.toggle_mark(&EditMark::Bold);
    assert!(d.set_link(Some("https://x.y")));
    mirrored(&start, &mut d);
    d.undo();
    d.undo();
    assert!(d.blocks().iter().all(|b| b.cells[0].marks.is_empty()));
}

#[test]
fn a_block_inserted_from_inside_a_table_goes_after_the_whole_table() {
    let mut d = paragraphs(&["before"]);
    d.insert_table(3, 2);
    assert!(d.blocks()[1].kind.is_row());
    assert!(d.insert_atom(BlockKind::Divider));
    let kinds: Vec<bool> = d.blocks().iter().map(|b| b.kind.is_row()).collect();
    assert_eq!(kinds, [false, true, true, true, false, false]);
    assert_eq!(d.blocks()[4].kind, BlockKind::Divider);
    d.place(at(2, 0), false);
    d.insert_table(2, 2);
    let rows: Vec<bool> = d.blocks().iter().map(|b| b.kind.is_row()).collect();
    assert_eq!(rows[1..4], [true, true, true]);
    let BlockKind::Row { table: first, .. } = d.blocks()[1].kind else {
        panic!("a row");
    };
    for b in &d.blocks()[1..4] {
        assert!(matches!(b.kind, BlockKind::Row { table, .. } if table == first));
    }
}

#[test]
fn a_table_walks_its_cells_with_tab_and_grows_a_row_past_the_last() {
    let mut d = paragraphs(&["before"]);
    let start = d.clone();
    d.insert_table(2, 2);
    assert_eq!(d.blocks().len(), 3);
    assert_eq!(
        d.caret(),
        DocPos {
            block: 1,
            cell: 0,
            offset: 0
        }
    );
    d.type_text("a");
    assert!(d.tab(false));
    d.type_text("b");
    d.tab(false);
    assert_eq!(
        d.caret(),
        DocPos {
            block: 2,
            cell: 0,
            offset: 0
        }
    );
    d.tab(false);
    d.tab(false);
    assert_eq!(d.blocks().len(), 4, "Tab past the last cell adds a row");
    assert!(d.tab(true));
    assert_eq!(d.caret().block, 2);
    assert!(d.insert_column(true));
    assert_eq!(d.blocks()[1].cells.len(), 3);
    assert!(d.delete_column());
    assert_eq!(texts(&d)[1], "a\tb");
    mirrored(&start, &mut d);
    d.undo();
    assert_eq!(d.blocks()[1].cells.len(), 3);
}

#[test]
fn motion_by_character_word_cell_block_and_document() {
    let mut d = paragraphs(&["one two-three", "four"]);
    d.move_caret(CaretMove::WordRight, false);
    assert_eq!(d.caret(), at(0, 3));
    d.move_caret(CaretMove::WordRight, false);
    assert_eq!(d.caret(), at(0, 7));
    d.move_caret(CaretMove::WordLeft, false);
    assert_eq!(d.caret(), at(0, 4));
    d.move_caret(CaretMove::BlockEnd, false);
    d.move_caret(CaretMove::Right, false);
    assert_eq!(d.caret(), at(1, 0));
    d.move_caret(CaretMove::WordLeft, false);
    assert_eq!(d.caret(), at(0, 13));
    d.move_caret(CaretMove::DocEnd, true);
    assert_eq!(d.selected_text(), "\nfour");
    d.move_caret(CaretMove::Left, false);
    assert_eq!(
        d.caret(),
        at(0, 13),
        "a plain move collapses a selection to its start"
    );
    d.move_caret(CaretMove::DocStart, false);
    assert_eq!(d.caret(), at(0, 0));
    d.move_caret(CaretMove::Down, false);
    assert_eq!(d.caret().block, 1);
    d.select_all();
    assert_eq!(d.selected_text(), "one two-three\nfour");
    d.select_word_at(at(0, 5));
    assert_eq!(d.selected_text(), "two");
    d.select_block(1);
    assert_eq!(d.selected_text(), "four");
}
