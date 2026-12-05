//! Other people's carets in the editor.
//!
//! A block with two people in it draws its text once, with each caret, each
//! selection and each name flag keyed beside it; the page holds one row per
//! block of the document; a person in the block the caret is in still shows.

use super::fixture::paragraphs;
use super::margin::editor_view_peers;
use super::model::BlockKey;
use super::peers::PeerMark;
use super::state::BlockEditor;
use super::tests_input::{LENS, VIEWPORT, settle};
use crate::locale::Locale;
use crate::theme::rune::{Cx, El, Env, Runtime};
use crate::theme::{Embedded, UiTheme};

fn peer(block: u64, caret: usize, name: &str) -> PeerMark {
    PeerMark {
        block: BlockKey(block),
        cell: 0,
        caret,
        selection: (caret > 2).then_some(0..caret),
        name: name.to_owned(),
        tint: name.to_lowercase(),
    }
}

fn draw(s: &BlockEditor, _: &mut Cx<BlockEditor>) -> El {
    let t = UiTheme::embedded(Embedded::Systemprompt).tokens(false);
    let peers = vec![peer(1, 4, "Ana"), peer(1, 1, "Bram"), peer(0, 2, "Cleo")];
    editor_view_peers(t, s, LENS, peers)
}

fn rig() -> Runtime<BlockEditor> {
    let doc = paragraphs(&["First block", "Second block here", "Third"]);
    let mut rt = Runtime::new(
        BlockEditor::new("ed", doc, Locale::En),
        draw,
        VIEWPORT,
        Env::new(false, 2.0),
    );
    rt.check_live_only(false);
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

fn count(rt: &Runtime<BlockEditor>, key: impl Fn(&str) -> bool) -> usize {
    rt.elements()
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(&key))
        .count()
}

#[test]
fn two_people_in_a_block_draw_its_text_once() {
    let rt = rig();
    assert_eq!(count(&rt, |k| k == "ed-t1-0"), 1);
    for key in [
        "editor-peer-0-caret",
        "editor-peer-0-selection",
        "editor-peer-0-flag",
        "editor-peer-1-caret",
        "editor-peer-1-flag",
    ] {
        assert!(rt.find(key).is_some(), "{key} is drawn");
    }
    assert!(rt.find("editor-peer-1-selection").is_none());
}

#[test]
fn the_page_holds_one_row_per_block() {
    let rt = rig();
    let rows = count(&rt, |k| {
        k.strip_prefix("ed-b")
            .is_some_and(|n| n.parse::<u64>().is_ok())
    });
    assert_eq!(rows, rt.state.doc().blocks().len());
}

#[test]
fn a_person_in_the_caret_block_still_shows() {
    let rt = rig();
    assert!(rt.find("editor-peer-2-flag").is_some());
    assert_eq!(count(&rt, |k| k == "ed-t0-0"), 0);
}
