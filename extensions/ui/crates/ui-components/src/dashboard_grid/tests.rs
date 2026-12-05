//! The tracks per size class and how cells pack into rows.

use super::{DashboardGrid, Span};
use crate::size_class::SizeClass;

#[test]
fn tracks_follow_the_size_class() {
    assert_eq!(DashboardGrid::tracks(SizeClass::Compact), 1);
    assert_eq!(DashboardGrid::tracks(SizeClass::Regular), 2);
    assert_eq!(DashboardGrid::tracks(SizeClass::Wide), 3);
}

#[test]
fn ones_fill_a_row_then_wrap() {
    let spans = [Span::One; 5];
    assert_eq!(
        DashboardGrid::place(&spans, 2),
        vec![vec![0, 1], vec![2, 3], vec![4]]
    );
}

#[test]
fn a_two_and_a_one_share_three_tracks() {
    let spans = [Span::Two, Span::One, Span::One];
    assert_eq!(DashboardGrid::place(&spans, 3), vec![vec![0, 1], vec![2]]);
}

#[test]
fn a_full_cell_takes_a_row_alone_and_order_is_kept() {
    let spans = [Span::One, Span::Full, Span::One, Span::Two, Span::One];
    assert_eq!(
        DashboardGrid::place(&spans, 3),
        vec![vec![0], vec![1], vec![2, 3], vec![4]]
    );
    let spans = [Span::One, Span::Two, Span::Full, Span::One];
    assert_eq!(
        DashboardGrid::place(&spans, 3),
        vec![vec![0, 1], vec![2], vec![3]]
    );
}

#[test]
fn one_track_puts_every_cell_in_its_own_row() {
    let spans = [Span::One, Span::Two, Span::Full];
    assert_eq!(
        DashboardGrid::place(&spans, 1),
        vec![vec![0], vec![1], vec![2]]
    );
}

#[test]
fn no_cells_and_no_tracks_are_safe() {
    assert_eq!(DashboardGrid::place(&[], 3).len(), 0);
    assert_eq!(DashboardGrid::place(&[Span::Full], 0), vec![vec![0]]);
}
