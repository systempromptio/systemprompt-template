//! Moving the highlight through a list, and matching a search against it.

use systemprompt_harness_views::pickers::search::{initial, matches, step};

#[test]
fn the_highlight_wraps_at_both_ends_of_a_list() {
    assert_eq!(step(Some(2), 3, 1), Some(0));
    assert_eq!(step(Some(0), 3, -1), Some(2));
    assert_eq!(step(Some(1), 3, 1), Some(2));
}

#[test]
fn with_nothing_highlighted_a_step_lands_on_the_end_it_moves_from() {
    assert_eq!(step(None, 4, 1), Some(0));
    assert_eq!(step(None, 4, -1), Some(3));
    assert_eq!(step(None, 0, 1), None);
}

#[test]
fn a_highlight_still_in_range_is_kept_and_one_out_of_range_moves_to_the_first() {
    assert_eq!(initial(Some(2), 5), Some(2));
    assert_eq!(initial(Some(7), 5), Some(0));
    assert_eq!(initial(None, 0), None);
}

#[test]
#[ignore = "parity ledger: the highlight is kept by position, so removing the highlighted last option moves it to the first instead of the new last"]
fn removing_the_highlighted_last_option_highlights_the_new_last() {
    assert_eq!(initial(Some(3), 3), Some(2));
}

#[test]
#[ignore = "parity ledger: search folds case but not accents, so an unaccented query misses an accented option"]
fn a_search_ignores_accents() {
    assert!(matches("cafe", &["Café"]));
    assert!(matches("café", &["cafe"]));
}
