//! The cases of `DynWork`'s spot.test.ts for the inline popup's close rules.

use super::{Anchor, AnchoredState};

const A: Anchor = Anchor {
    x: 1.0,
    y: 2.0,
    w: 3.0,
    h: 4.0,
};
const B: Anchor = Anchor {
    x: 9.0,
    y: 9.0,
    w: 3.0,
    h: 4.0,
};

#[test]
fn a_spot_opens_the_popover() {
    let mut s = AnchoredState::default();
    s.offer(A);
    assert_eq!(s.spot(), Some(A));
}

#[test]
fn a_new_spot_moves_an_empty_popover() {
    let mut s = AnchoredState::default();
    s.offer(A);
    s.offer(B);
    assert_eq!(s.spot(), Some(B));
}

#[test]
fn a_new_spot_leaves_a_written_popover_where_it_is() {
    let mut s = AnchoredState::default();
    s.offer(A);
    s.set_draft("note");
    s.offer(B);
    assert_eq!(s.spot(), Some(A));
}

#[test]
fn outside_closes_an_empty_popover_and_keeps_a_written_one() {
    let mut s = AnchoredState::default();
    s.offer(A);
    s.set_draft("  ");
    s.outside();
    assert_eq!(s.spot(), None);
    s.offer(A);
    s.set_draft("kept");
    s.outside();
    assert_eq!(s.spot(), Some(A));
}

#[test]
fn escape_closes_and_drops_the_draft() {
    let mut s = AnchoredState::default();
    s.offer(A);
    s.set_draft("gone");
    s.escape();
    assert_eq!((s.spot(), s.draft()), (None, ""));
}

#[test]
fn nothing_opens_while_paused() {
    let mut s = AnchoredState::default();
    s.set_paused(true);
    s.offer(A);
    assert_eq!(s.spot(), None);
}
