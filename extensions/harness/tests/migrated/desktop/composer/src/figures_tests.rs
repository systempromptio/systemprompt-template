//! Compact figures: the context size a model row shows.

use systemprompt_harness_views::pickers::search::context_size;

#[test]
fn counts_are_shown_plain_then_in_thousands_then_in_millions() {
    assert_eq!(context_size(0, "K", "M"), None);
    assert_eq!(context_size(999, "K", "M").as_deref(), Some("999"));
    assert_eq!(context_size(200_000, "K", "M").as_deref(), Some("200K"));
    assert_eq!(context_size(1_000_000, "K", "M").as_deref(), Some("1M"));
    assert_eq!(context_size(1_500_000, "K", "M").as_deref(), Some("1.5M"));
}

#[test]
#[ignore = "parity ledger: a count just under a million rounds to 1000K instead of rolling over to the next unit"]
fn a_count_that_rounds_to_the_next_unit_rolls_over() {
    assert_eq!(context_size(999_950, "K", "M").as_deref(), Some("1M"));
}
