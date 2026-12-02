//! The document model's edits, without a runtime: typing, splitting and
//! merging blocks, carets crossing blocks and selections that span them.

use super::fixture::{BLOCKS, fifty_pages, run, words};
use super::model::{Dir, Doc, Kind, Pos};

fn doc(texts: &[&str]) -> Doc {
    Doc::new(
        texts
            .iter()
            .map(|t| (Kind::Paragraph, (*t).to_owned(), Vec::new()))
            .collect(),
    )
}

fn texts(d: &Doc) -> Vec<&str> {
    d.blocks.iter().map(|b| b.text.as_str()).collect()
}

#[test]
fn the_fixture_is_fifty_pages() {
    let d = fifty_pages();
    assert_eq!(d.blocks.len(), BLOCKS);
    let n = words(&d);
    assert!((24_000..=26_000).contains(&n), "{n} words");
    for kind in [Kind::Heading, Kind::Paragraph, Kind::Bullet, Kind::Row] {
        assert!(d.blocks.iter().any(|b| b.kind == kind), "{kind:?}");
    }
}

#[test]
fn typing_inserts_at_the_caret_and_grows_a_bold_run_it_is_inside() {
    let mut d = Doc::new(vec![(
        Kind::Paragraph,
        "bold rest".to_owned(),
        vec![run(0, 4)],
    )]);
    d.place(
        Pos {
            block: 0,
            offset: 2,
        },
        false,
    );
    d.insert("XY");
    assert_eq!(texts(&d), ["boXYld rest"]);
    assert_eq!(d.blocks[0].bold, [run(0, 6)]);
    assert_eq!(
        d.caret,
        Pos {
            block: 0,
            offset: 4
        }
    );
}

#[test]
fn enter_splits_a_block_and_its_runs_and_a_heading_continues_as_a_paragraph() {
    let mut d = Doc::new(vec![(Kind::Heading, "one two".to_owned(), vec![run(2, 6)])]);
    d.place(
        Pos {
            block: 0,
            offset: 4,
        },
        false,
    );
    d.enter();
    assert_eq!(texts(&d), ["one ", "two"]);
    assert_eq!(d.blocks[0].bold, [run(2, 4)]);
    assert_eq!(d.blocks[1].bold, [run(0, 2)]);
    assert_eq!(d.blocks[1].kind, Kind::Paragraph);
    assert_ne!(d.blocks[0].id, d.blocks[1].id);
    assert_eq!(
        d.caret,
        Pos {
            block: 1,
            offset: 0
        }
    );
}

#[test]
fn backspace_at_a_block_start_merges_it_into_the_one_before() {
    let mut d = doc(&["ab", "cd"]);
    d.place(
        Pos {
            block: 1,
            offset: 0,
        },
        false,
    );
    d.backspace();
    assert_eq!(texts(&d), ["abcd"]);
    assert_eq!(
        d.caret,
        Pos {
            block: 0,
            offset: 2
        }
    );
    d.backspace();
    assert_eq!(texts(&d), ["acd"]);
}

#[test]
fn arrows_cross_block_edges_on_character_boundaries() {
    let mut d = doc(&["aé", "b"]);
    d.place(
        Pos {
            block: 0,
            offset: 1,
        },
        false,
    );
    d.step(Dir::Right, false);
    assert_eq!(d.caret.offset, 3);
    d.step(Dir::Right, false);
    assert_eq!(
        d.caret,
        Pos {
            block: 1,
            offset: 0
        }
    );
    d.step(Dir::Left, false);
    assert_eq!(
        d.caret,
        Pos {
            block: 0,
            offset: 3
        }
    );
    d.step(Dir::Down, false);
    assert_eq!(
        d.caret,
        Pos {
            block: 1,
            offset: 1
        }
    );
    d.step(Dir::Up, false);
    assert_eq!(
        d.caret,
        Pos {
            block: 0,
            offset: 1
        }
    );
}

#[test]
fn shift_arrows_select_across_blocks_and_copy_joins_them() {
    let mut d = doc(&["one", "two", "three"]);
    d.place(
        Pos {
            block: 0,
            offset: 1,
        },
        false,
    );
    for _ in 0..8 {
        d.step(Dir::Right, true);
    }
    assert_eq!(
        d.caret,
        Pos {
            block: 2,
            offset: 1
        }
    );
    assert!(d.spans_blocks());
    assert_eq!(d.selected_text(), "ne\ntwo\nt");
    assert_eq!(d.selection_in(1), Some(0..3));
}

#[test]
fn typing_over_a_selection_across_blocks_joins_its_ends() {
    let mut d = doc(&["one", "two", "three"]);
    d.place(
        Pos {
            block: 2,
            offset: 2,
        },
        false,
    );
    d.place(
        Pos {
            block: 0,
            offset: 1,
        },
        true,
    );
    d.insert("-");
    assert_eq!(texts(&d), ["o-ree"]);
    assert_eq!(
        d.caret,
        Pos {
            block: 0,
            offset: 2
        }
    );
    assert!(!d.has_selection());
}

#[test]
fn every_edit_moves_the_revision_of_the_block_it_touches() {
    let mut d = doc(&["a", "b"]);
    let before = (d.blocks[0].rev, d.blocks[1].rev, d.shape);
    d.insert("x");
    assert_eq!((d.blocks[0].rev, d.blocks[1].rev), (before.0 + 1, before.1));
    d.enter();
    assert_eq!(d.shape, before.2 + 1);
}
