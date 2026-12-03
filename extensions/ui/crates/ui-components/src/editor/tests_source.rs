//! The clipboard and the document source, without a runtime.
//!
//! A fragment pasted back with its kinds and marks, plain text read as
//! markdown lines, the HTML form, and the editor refreshed from its source
//! with its caret kept by key and its edits coming out as operations.

use super::fixture::{VecSource, paragraphs, run};
use super::model::{BlockKey, BlockKind, EditBlock, EditDoc, EditMark, EditOp, Inline};
use super::source::{DocumentSource, SourceChange};
use super::state::BlockEditor;
use super::tests_model::{at, texts};
use crate::locale::Locale;

#[test]
fn a_fragment_pastes_back_with_its_kinds_and_marks_and_plain_text_reads_markdown() {
    let mut d = paragraphs(&["keep", "copy me", "tail"]);
    d.place(at(1, 0), false);
    d.place(at(1, 4), true);
    d.toggle_mark(&EditMark::Bold);
    d.select_block(1);
    let f = d.fragment().unwrap_or_else(|| panic!("a fragment"));
    assert_eq!(f.plain, "copy me");
    d.place(at(0, 4), false);
    d.paste_fragment(&f);
    assert_eq!(texts(&d)[0], "keepcopy me");
    assert_eq!(d.blocks()[0].cells[0].marks[0].range, run(4, 8));
    let html = super::model::fragment_html(&f);
    assert_eq!(html, "<p><strong>copy</strong> me</p>");
    d.place(at(2, 4), false);
    d.paste_plain("# Title\n- item\nplain");
    let kinds: Vec<BlockKind> = d.blocks().iter().map(|b| b.kind.clone()).collect();
    assert_eq!(
        kinds,
        [
            BlockKind::Paragraph,
            BlockKind::Paragraph,
            BlockKind::Paragraph,
            BlockKind::Bullet { level: 1 },
            BlockKind::Paragraph,
        ]
    );
    assert_eq!(
        texts(&d),
        ["keepcopy me", "copy me", "tailTitle", "item", "plain"]
    );
}

#[test]
fn read_only_keeps_a_pointer_selection_when_the_host_takes_its_ops() {
    let source = VecSource(paragraphs(&["one", "two"]));
    let mut ed = BlockEditor::open("ed", &source, Locale::En);
    ed.set_read_only(true);
    ed.doc.place(at(0, 1), false);
    ed.doc.place(at(1, 2), true);
    assert_eq!(ed.take_ops(), Vec::<EditOp>::new());
    assert_eq!((ed.doc().anchor(), ed.doc().caret()), (at(0, 1), at(1, 2)));
}

#[test]
fn a_block_removed_above_the_caret_leaves_its_neighbour_untouched() {
    let block =
        |k: u64, s: &str| EditBlock::new(BlockKey(k), BlockKind::Paragraph, vec![Inline::plain(s)]);
    let mut source = VecSource(EditDoc::new(vec![
        block(0, "one"),
        block(1, "two"),
        block(2, "three"),
    ]));
    let mut ed = BlockEditor::open("ed", &source, Locale::En);
    ed.doc.place(at(1, 1), false);
    ed.load();
    source.0 = EditDoc::new(vec![block(1, "two"), block(2, "three")]);
    ed.refresh(&source, &SourceChange::Blocks(vec![BlockKey(0)]));
    assert_eq!(ed.take_ops(), Vec::<EditOp>::new());
    assert_eq!(texts(ed.doc()), ["two", "three"]);
    assert_eq!(ed.doc().caret(), at(0, 1));
}

#[test]
fn lines_pasted_into_a_code_block_stay_in_it() {
    let code = BlockKind::Code { language: None };
    let mut d = EditDoc::new(vec![EditBlock::new(
        BlockKey(0),
        code.clone(),
        vec![Inline::plain("x")],
    )]);
    d.place(at(0, 1), false);
    d.paste_plain("# install\r\n- step\ncargo build");
    assert_eq!(d.blocks().len(), 1);
    assert_eq!(d.blocks()[0].kind, code);
    assert_eq!(texts(&d), ["x# install\n- step\ncargo build"]);
}

#[test]
fn a_document_left_empty_announces_its_new_paragraph_and_undo_restores_it() {
    let divider = EditBlock::new(BlockKey(0), BlockKind::Divider, Vec::new());
    let mut d = EditDoc::new(vec![divider]);
    d.backspace();
    d.type_text("x");
    let ops = d.take_ops();
    assert!(
        matches!(
            ops.as_slice(),
            [
                EditOp::DeleteBlock { .. },
                EditOp::InsertBlock { after: None, block: made },
                EditOp::InsertText { block, .. },
            ] if made.key == *block
        ),
        "{ops:?}"
    );
    assert!(d.undo());
    assert!(d.undo());
    let kinds: Vec<BlockKind> = d.blocks().iter().map(|b| b.kind.clone()).collect();
    assert_eq!(kinds, [BlockKind::Divider]);
}

#[test]
fn an_empty_source_hears_of_the_paragraph_with_the_first_edit() {
    let mut d = EditDoc::new(Vec::new());
    assert_eq!(d.take_ops(), Vec::<EditOp>::new());
    d.type_text("hi");
    let ops = d.take_ops();
    assert!(
        matches!(
            ops.as_slice(),
            [EditOp::InsertBlock { after: None, block: made }, EditOp::InsertText { block, .. }]
                if made.key == *block
        ),
        "{ops:?}"
    );
}

#[test]
fn undo_after_a_collaborator_rewrote_the_block_stays_on_character_boundaries() {
    let mut source = VecSource(paragraphs(&["abc"]));
    let mut ed = BlockEditor::open("ed", &source, Locale::En);
    ed.doc.place(at(0, 3), false);
    ed.doc.type_text("x");
    ed.load();
    source.0 = EditDoc::new(vec![EditBlock::new(
        BlockKey(0),
        BlockKind::Paragraph,
        vec![Inline::plain("\u{65e5}\u{672c}")],
    )]);
    ed.refresh(&source, &SourceChange::Blocks(vec![BlockKey(0)]));
    assert!(ed.doc.undo());
    assert_eq!(texts(ed.doc())[0], "\u{65e5}\u{672c}");
}

#[test]
fn the_editor_refreshes_from_its_source_and_keeps_its_caret_by_key() {
    let mut source = VecSource(paragraphs(&["one", "two", "three"]));
    let mut ed = BlockEditor::open("ed", &source, Locale::En);
    ed.doc.place(at(2, 2), false);
    ed.load();
    let mut remote = source.0.clone();
    remote.place(at(0, 0), false);
    remote.enter();
    remote.take_ops();
    source.0 = remote;
    ed.refresh(&source, &SourceChange::Structure);
    assert_eq!(ed.doc().blocks().len(), 4);
    assert_eq!(ed.doc().caret(), at(3, 2));
    source.0.place(at(3, 0), false);
    source.0.type_text("X");
    ed.refresh(&source, &SourceChange::Blocks(vec![BlockKey(2)]));
    assert_eq!(texts(ed.doc())[3], "Xthree");
    assert_eq!(ed.field.text, "Xthree");
    assert!(source.read_block(BlockKey(9)).is_none());
    ed.doc.type_text("y");
    ed.load();
    let ops = ed.take_ops();
    assert!(
        matches!(
            ops.as_slice(),
            [EditOp::InsertText {
                block: BlockKey(2),
                ..
            }]
        ),
        "{ops:?}"
    );
}
