//! The clipboard and the document source, without a runtime.
//!
//! A fragment pasted back with its kinds and marks, plain text read as
//! markdown lines, the HTML form, and the editor refreshed from its source
//! with its caret kept by key and its edits coming out as operations.

use super::fixture::{VecSource, paragraphs, run};
use super::model::{BlockKey, BlockKind, EditMark, EditOp};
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
    assert!(kinds.contains(&BlockKind::Bullet { level: 1 }), "{kinds:?}");
    assert!(
        texts(&d)
            .iter()
            .any(|t| t == "tail# Title" || t == "tailTitle")
    );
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
