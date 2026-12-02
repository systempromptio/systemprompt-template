//! Drops and keyboard steps at the ends and in the middle.

use super::{move_item, step};

#[test]
fn a_drop_moves_the_item() {
    let mut v = vec![1, 2, 3];
    assert!(move_item(&mut v, 0, 2));
    assert_eq!(v, vec![2, 3, 1]);
}

#[test]
fn an_out_of_range_drop_changes_nothing() {
    let mut v = vec![1, 2];
    assert!(!move_item(&mut v, 0, 5));
    assert_eq!(v, vec![1, 2]);
}

#[test]
fn steps_stop_at_the_ends() {
    let mut v = vec![1, 2, 3];
    assert_eq!(step(&mut v, 0, false), None);
    assert_eq!(step(&mut v, 2, true), None);
    assert_eq!(step(&mut v, 1, true), Some(2));
    assert_eq!(v, vec![1, 3, 2]);
}
