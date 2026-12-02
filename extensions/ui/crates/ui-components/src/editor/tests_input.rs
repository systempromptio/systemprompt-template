//! The editor in Rune's headless runtime: typing, Return and Backspace across
//! blocks, arrows and Shift arrows over block edges with copy, IME
//! composition and commit, a press placing the caret, a pointer drag
//! selecting across blocks, and the 1,500-block document virtualised with
//! the caret kept in view.

use super::fixture::fifty_pages;
use super::model::{Doc, Kind, Pos};
use super::state::Editor;
use super::view::{FIELD, view};
use crate::theme::rune::clipboard::{MemoryClipboard, memory};
use crate::theme::rune::{Env, Ime, Key, KeyEvent, Mods, Runtime};

pub(super) const VIEWPORT: (f32, f32) = (1280.0, 800.0);
pub(super) const DT: f64 = 1.0 / 60.0;

pub(super) fn rig(doc: Doc) -> Runtime<Editor> {
    let mut rt = Runtime::new(Editor::new(doc), view, VIEWPORT, Env::new(false, 2.0));
    rt.check_live_only(false);
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus(FIELD, false));
    settle(&mut rt);
    rt
}

pub(super) fn settle(rt: &mut Runtime<Editor>) {
    for _ in 0..30 {
        rt.frame(DT);
    }
}

pub(super) fn press(rt: &mut Runtime<Editor>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    rt.frame(DT);
}

fn plain(rt: &mut Runtime<Editor>, key: Key) {
    press(rt, key, Mods::default());
}

fn shift() -> Mods {
    Mods {
        shift: true,
        ..Mods::default()
    }
}

fn small() -> Doc {
    let texts = ["first block", "second block", "third block", "fourth block"];
    Doc::new(
        texts
            .iter()
            .map(|t| (Kind::Paragraph, (*t).to_owned(), Vec::new()))
            .collect(),
    )
}

fn texts(rt: &Runtime<Editor>) -> Vec<String> {
    rt.state.doc.blocks.iter().map(|b| b.text.clone()).collect()
}

#[test]
fn typing_reaches_the_caret_block_through_rune_s_field() {
    let mut rt = rig(small());
    assert!(rt.state.field.focused, "the field takes focus");
    plain(&mut rt, Key::Text("x".into()));
    assert_eq!(texts(&rt)[0], "xfirst block");
    assert_eq!(
        rt.state.doc.caret,
        Pos {
            block: 0,
            offset: 1
        }
    );
}

#[test]
fn return_splits_and_backspace_merges_with_the_field_following_the_caret() {
    let mut rt = rig(small());
    plain(&mut rt, Key::End);
    plain(&mut rt, Key::Enter);
    settle(&mut rt);
    assert_eq!(texts(&rt).len(), 5);
    assert_eq!(
        rt.state.doc.caret,
        Pos {
            block: 1,
            offset: 0
        }
    );
    plain(&mut rt, Key::Text("new".into()));
    assert_eq!(texts(&rt)[1], "new");
    for _ in 0..4 {
        plain(&mut rt, Key::Backspace);
    }
    settle(&mut rt);
    assert_eq!(texts(&rt).len(), 4);
    assert_eq!(texts(&rt)[0], "first block");
    assert_eq!(
        rt.state.doc.caret,
        Pos {
            block: 0,
            offset: 11
        }
    );
}

#[test]
fn arrows_cross_blocks_and_shift_selects_across_them_and_copies() {
    let board: MemoryClipboard = memory();
    let mut rt = rig(small());
    rt.use_clipboard(&board);
    plain(&mut rt, Key::End);
    plain(&mut rt, Key::Right);
    settle(&mut rt);
    assert_eq!(
        rt.state.doc.caret,
        Pos {
            block: 1,
            offset: 0
        }
    );
    for _ in 0..("second block".len() + 1 + 5) {
        press(&mut rt, Key::Right, shift());
        rt.frame(DT);
    }
    settle(&mut rt);
    assert_eq!(
        rt.state.doc.anchor,
        Pos {
            block: 1,
            offset: 0
        }
    );
    assert_eq!(
        rt.state.doc.caret,
        Pos {
            block: 2,
            offset: 5
        }
    );
    press(
        &mut rt,
        Key::Command('c'),
        Mods {
            cmd: true,
            ..Mods::default()
        },
    );
    settle(&mut rt);
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some("second block\nthird")
    );
}

#[test]
fn ime_preedit_shows_in_the_field_and_its_commit_lands_in_the_document() {
    let mut rt = rig(small());
    rt.ime(Ime::Enabled);
    rt.ime(Ime::Preedit("にほ".into(), Some((6, 6)), Vec::new()));
    rt.frame(DT);
    assert_eq!(
        rt.state
            .field
            .preedit()
            .map(|(p, _)| p.to_owned())
            .as_deref(),
        Some("にほ")
    );
    assert_eq!(texts(&rt)[0], "first block", "preedit is not text yet");
    rt.ime(Ime::Commit("日本".into()));
    rt.frame(DT);
    settle(&mut rt);
    assert_eq!(texts(&rt)[0], "日本first block");
    assert_eq!(rt.state.doc.caret.offset, "日本".len());
}

#[test]
fn a_press_on_another_block_puts_the_caret_under_the_pointer() {
    let mut rt = rig(small());
    let at = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("t2-0"))
        .map_or_else(|| panic!("third block not laid out"), |e| e.rect);
    // Why: a little way into the words, not the middle of a full-width row,
    // which lies past the end of so short a text.
    let (x, y) = (at[0] + 20.0, at[1] + at[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    let caret = rt.state.doc.caret;
    assert_eq!(caret.block, 2);
    assert!(
        caret.offset > 0 && caret.offset < "third block".len(),
        "{caret:?}"
    );
    plain(&mut rt, Key::Text("|".into()));
    assert!(texts(&rt)[2].contains('|'));
}

#[test]
fn a_drag_selects_across_blocks_and_copy_takes_them() {
    let board: MemoryClipboard = memory();
    let mut rt = rig(small());
    rt.use_clipboard(&board);
    let rect = |rt: &Runtime<Editor>, key: &str| {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .map_or_else(|| panic!("no {key}"), |e| e.rect)
    };
    let from = rect(&rt, "t1-0");
    let to = rect(&rt, "t3-0");
    rt.pointer_down(from[0] + 1.0, from[1] + from[3] / 2.0);
    for i in 1..=8 {
        let f = i as f32 / 8.0;
        rt.pointer_move(
            (to[0] + to[2] - 1.0 - from[0]).mul_add(f, from[0]),
            (to[1] - from[1] + to[3] / 2.0).mul_add(f, from[1]),
        );
        rt.frame(DT);
    }
    rt.pointer_up(to[0] + to[2] - 1.0, to[1] + to[3] / 2.0);
    settle(&mut rt);
    assert_eq!(rt.state.doc.anchor.block, 1, "{:?}", rt.state.doc.anchor);
    assert_eq!(rt.state.doc.caret.block, 3, "{:?}", rt.state.doc.caret);
    press(
        &mut rt,
        Key::Command('c'),
        Mods {
            cmd: true,
            ..Mods::default()
        },
    );
    settle(&mut rt);
    let copied = board.text().map(|t| t.to_string()).unwrap_or_default();
    assert!(copied.contains("third block"), "{copied:?}");
}

fn mounted_rows(rt: &Runtime<Editor>) -> usize {
    rt.elements()
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with('b')) && !e.exiting)
        .count()
}

#[test]
fn the_fifty_page_document_mounts_a_window_and_the_caret_stays_in_view() {
    let mut rt = rig(fifty_pages());
    let mounted = mounted_rows(&rt);
    assert!(
        mounted > 10 && mounted < 300,
        "{mounted} rows mounted of 1500"
    );
    let mut presses = 0;
    while rt.state.doc.caret.block < 120 && presses < 1_500 {
        plain(&mut rt, Key::Down);
        presses += 1;
    }
    settle(&mut rt);
    assert!(
        rt.state.doc.caret.block >= 120,
        "caret at {:?} after {presses}",
        rt.state.doc.caret
    );
    let (_, y) = rt
        .find(FIELD)
        .unwrap_or_else(|| panic!("the caret's field is not built"));
    assert!(y > 0.0 && y < VIEWPORT.1, "caret field at y {y}");
    assert!(mounted_rows(&rt) < 300);
}
