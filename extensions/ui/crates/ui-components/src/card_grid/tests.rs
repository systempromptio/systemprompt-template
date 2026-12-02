//! Column counts at, under and over the minimum width.

use super::columns;

#[test]
fn a_narrow_grid_keeps_one_column() {
    assert_eq!(columns(100.0, 240.0, 16.0).0, 1);
}

#[test]
fn columns_fit_with_their_gaps() {
    assert_eq!(columns(496.0, 240.0, 16.0), (2, 240.0));
    assert_eq!(columns(495.0, 240.0, 16.0).0, 1);
}
