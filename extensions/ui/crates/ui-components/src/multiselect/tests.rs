//! The "all" rules of fields.test.ts's multiselect cases.

use super::{MultiPick, Pick};

fn field(all: bool) -> MultiPick {
    MultiPick::new(vec!["a".into(), "b".into(), "c".into()], all)
}

#[test]
fn all_counts_every_choice_as_picked() {
    assert_eq!(field(true).picked(&Pick::All), vec!["a", "b", "c"]);
}

#[test]
fn all_without_the_all_default_picks_nothing() {
    assert_eq!(field(false).picked(&Pick::All), Vec::<String>::new());
}

#[test]
fn unpicking_one_from_all_leaves_the_rest() {
    assert_eq!(
        field(true).toggled(&Pick::All, "b"),
        Pick::Some(vec!["a".into(), "c".into()])
    );
}

#[test]
fn picking_every_choice_again_returns_to_all() {
    let held = Pick::Some(vec!["a".into(), "c".into()]);
    assert_eq!(field(true).toggled(&held, "b"), Pick::All);
}

#[test]
fn a_field_without_the_all_default_keeps_the_list() {
    let held = Pick::Some(vec!["a".into(), "c".into()]);
    assert_eq!(
        field(false).toggled(&held, "b"),
        Pick::Some(vec!["a".into(), "c".into(), "b".into()])
    );
}
