//! The snippet drawn and cut: `DynWork`'s Brain snippets (the sentence that
//! holds the first match, an ellipsis where text was cut, each match
//! highlighted inside the running text) and the empty state.

use super::{Snippet, cut};
use crate::locale::Locale;
use crate::row_editor::harness::{field, node, runtime, tokens};
use crate::theme::rune::{Cx, El, col};

#[test]
fn a_cut_starts_at_the_sentence_holding_the_first_match() {
    let part = cut("Intro here. Backups are kept for days. More.", "kept", 20);
    assert_eq!(part.text, "Backups are kept for");
    assert!(part.before && part.after);
}

#[test]
fn a_text_matching_at_its_start_is_not_cut_before() {
    let part = cut("Kept short", "kept", 40);
    assert_eq!(part.text, "Kept short");
    assert!(!part.before && !part.after);
}

#[test]
fn a_cut_never_splits_a_character() {
    let part = cut("ééééé", "x", 2);
    assert_eq!(part.text, "éé");
}

struct State;

fn view(_: &State, _: &mut Cx<State>) -> El {
    let t = tokens();
    col()
        .child(
            Snippet::new("hit", "Intro. Backups are kept for days.", "kept")
                .length(18)
                .size_class(crate::size_class::SizeClass::Compact)
                .build(t),
        )
        .child(Snippet::new("whole", "Plain words", "").build(t))
        .child(Snippet::new("none", " ", "x").locale(Locale::Es).build(t))
}

#[test]
fn the_snippet_reads_whole_with_its_cut_marks() {
    let rt = runtime(State, view);
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "hit"), "name"),
        Some("\u{2026}Backups are kept f\u{2026}"),
        "{tree:#}"
    );
    assert_eq!(field(node(&tree, "whole"), "name"), Some("Plain words"));
    assert_eq!(
        field(node(&tree, "none"), "name"),
        Some("No hay vista previa de este documento")
    );
}
