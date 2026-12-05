//! The editor's right margin.
//!
//! With a margin every block has the column beside it and a marked block
//! its mark, right of the block's words and in its row; without one no
//! block has the column; a press on a mark runs it; and a block is named
//! and gone to by its place.

use super::fixture::paragraphs;
use super::margin::{editor_view_margin, editor_view_with};
use super::model::{BlockKey, DocPos};
use super::state::BlockEditor;
use super::tests_input::{LENS, VIEWPORT, settle};
use crate::locale::Locale;
use crate::margin_mark::{MarginMark, margin_key, mark_key};
use crate::theme::rune::motion_gate::Run;
use crate::theme::rune::{Cx, El, Env, Runtime, Tx};
use crate::theme::{Embedded, UiTheme};

const TEXTS: [&str; 3] = ["First block", "Second block here", "Third"];

fn marked(s: &BlockEditor, _: &mut Cx<BlockEditor>) -> El {
    let t = UiTheme::embedded(Embedded::Systemprompt).tokens(false);
    let mark = MarginMark::new(
        mark_key(1),
        "Comments here: 2",
        2,
        |s: &mut BlockEditor, _: &mut Tx| s.go_to(2),
    )
    .current(true);
    editor_view_margin(t, s, (LENS, Vec::new()), vec![(BlockKey(1), mark)])
}

fn plain(s: &BlockEditor, _: &mut Cx<BlockEditor>) -> El {
    let t = UiTheme::embedded(Embedded::Systemprompt).tokens(false);
    editor_view_with(t, s, LENS)
}

fn rig(view: fn(&BlockEditor, &mut Cx<BlockEditor>) -> El) -> Runtime<BlockEditor> {
    let mut rt = Runtime::new(
        BlockEditor::new("ed", paragraphs(&TEXTS), Locale::En),
        view,
        VIEWPORT,
        Env::new(false, 2.0),
    );
    rt.check_live_only(false);
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

fn rect(rt: &Runtime<BlockEditor>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .map_or_else(|| panic!("no element keyed {key}"), |e| e.rect)
}

#[test]
fn every_block_has_the_margin_and_the_marked_one_its_mark() {
    let rt = rig(marked);
    for n in 0..TEXTS.len() {
        assert!(
            rt.find(&margin_key(n)).is_some(),
            "block {n} has the margin"
        );
    }
    assert!(rt.find(&mark_key(1)).is_some());
    assert!(rt.find(&mark_key(0)).is_none());
    assert!(rt.find(&mark_key(2)).is_none());
}

#[test]
fn without_a_margin_no_block_has_the_column() {
    let rt = rig(plain);
    assert!(rt.find(&margin_key(0)).is_none());
    assert!(rt.find(&mark_key(1)).is_none());
}

#[test]
fn the_mark_sits_in_its_blocks_row_right_of_the_words() {
    let rt = rig(marked);
    let row = rect(&rt, "ed-b1");
    let mark = rect(&rt, &mark_key(1));
    let column = rect(&rt, &margin_key(1));
    assert!(
        mark[1] >= row[1] - 1.0 && mark[1] < row[1] + row[3],
        "the mark at y {} is in the row {row:?}",
        mark[1]
    );
    assert!(
        column[0] > row[0] + row[2] / 2.0,
        "the margin at x {} is the row's right side {row:?}",
        column[0]
    );
    assert!(
        column[0] + column[2] <= row[0] + row[2] + 1.0,
        "the margin {column:?} stays inside the row {row:?}"
    );
    assert!(
        (rect(&rt, &margin_key(0))[0] - column[0]).abs() < f32::EPSILON,
        "every block's margin is one column"
    );
}

#[test]
fn a_press_on_the_mark_runs_it() {
    let mut rt = rig(marked);
    Run::tap(&mut rt, &mark_key(1));
    rt.frame(0.0);
    assert_eq!(rt.state.doc().caret().block, 2);
}

#[test]
fn a_block_is_named_and_gone_to_by_its_place() {
    let mut s = BlockEditor::new("ed", paragraphs(&TEXTS), Locale::En);
    assert_eq!(s.block_part(1).as_deref(), Some("ed-b1"));
    assert_eq!(s.block_part(9), None);
    s.go_to(2);
    assert_eq!(
        s.doc().caret(),
        DocPos {
            block: 2,
            cell: 0,
            offset: 0
        }
    );
    s.go_to(9);
    assert_eq!(
        s.doc().caret().block,
        2,
        "a place past the end moves nothing"
    );
}
