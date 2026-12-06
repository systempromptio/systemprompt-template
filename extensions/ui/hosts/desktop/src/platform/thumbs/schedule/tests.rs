//! The asks' pacing: two at once, eight seconds each, a card with none asked
//! again fifteen seconds later three times, and the cards off screen only
//! once the cards on screen are answered.

use std::time::{Duration, Instant};

use super::super::ThumbKey;
use super::{ASK_LIMIT, ASK_TIMEOUT, Asks, Card, RETRY_AFTER, RETRY_TIMES};

fn key(document: &str) -> ThumbKey {
    ThumbKey {
        document: document.to_owned(),
        revision: "r1".to_owned(),
    }
}

fn cards(shown: &[&str], off: &[&str]) -> Vec<Card> {
    let on = shown.iter().map(|d| Card {
        key: key(d),
        shown: true,
    });
    let away = off.iter().map(|d| Card {
        key: key(d),
        shown: false,
    });
    on.chain(away).collect()
}

fn none(_: &ThumbKey) -> bool {
    false
}

#[test]
fn at_most_two_ask_at_a_time_in_the_order_the_cards_stand() {
    let (mut asks, now) = (Asks::default(), Instant::now());
    let row = cards(&["a", "b", "c"], &[]);
    assert_eq!(asks.next(now, &row, none), vec![key("a"), key("b")]);
    assert_eq!(asks.flying(), ASK_LIMIT);
    assert!(
        asks.next(now, &row, none).is_empty(),
        "both slots are taken"
    );
    asks.answered(&key("a"));
    let kept = |k: &ThumbKey| k.document == "a";
    assert_eq!(asks.next(now, &row, kept), vec![key("c")]);
}

#[test]
fn a_card_with_a_picture_is_not_asked_for() {
    let (mut asks, now) = (Asks::default(), Instant::now());
    let row = cards(&["a", "b"], &[]);
    let asked = asks.next(now, &row, |k| k.document == "a");
    assert_eq!(asked, vec![key("b")]);
}

#[test]
fn a_card_answered_none_asks_again_fifteen_seconds_later_three_times_then_not() {
    let (mut asks, start) = (Asks::default(), Instant::now());
    let row = cards(&["a"], &[]);
    let mut now = start;
    for round in 0..=RETRY_TIMES {
        assert_eq!(asks.next(now, &row, none), vec![key("a")], "ask {round}");
        asks.missed(&key("a"), now);
        assert!(
            asks.next(
                (now + RETRY_AFTER)
                    .checked_sub(Duration::from_secs(1))
                    .unwrap_or(now),
                &row,
                none
            )
            .is_empty(),
            "not before the wait is over"
        );
        now += RETRY_AFTER;
    }
    assert!(
        asks.next(now, &row, none).is_empty(),
        "after the third retry the revision is left alone"
    );
    assert_eq!(asks.wake_in(now), None, "nothing is left to wake for");
}

#[test]
fn an_ask_that_outruns_its_time_counts_as_none_and_frees_its_place() {
    let (mut asks, start) = (Asks::default(), Instant::now());
    let row = cards(&["a", "b", "c"], &[]);
    assert_eq!(asks.next(start, &row, none).len(), 2);
    assert_eq!(asks.wake_in(start), Some(ASK_TIMEOUT));
    let late = start + ASK_TIMEOUT;
    assert_eq!(asks.next(late, &row, none), vec![key("c")]);
    assert_eq!(
        asks.flying(),
        1,
        "the two that ran out are no longer in flight"
    );
}

#[test]
fn the_cards_off_screen_wait_for_the_ones_on_screen_and_ask_one_at_a_time() {
    let (mut asks, now) = (Asks::default(), Instant::now());
    let row = cards(&["a"], &["x", "y"]);
    assert_eq!(asks.next(now, &row, none), vec![key("a")]);
    assert!(
        asks.next(now, &row, none).is_empty(),
        "the card on screen is still in flight"
    );
    asks.answered(&key("a"));
    let kept = |k: &ThumbKey| k.document == "a";
    assert_eq!(asks.next(now, &row, kept), vec![key("x")]);
    assert!(
        asks.next(now, &row, kept).is_empty(),
        "one card off screen at a time"
    );
}

#[test]
fn a_card_on_screen_that_waits_for_its_retry_lets_the_cards_off_screen_go() {
    let (mut asks, now) = (Asks::default(), Instant::now());
    let row = cards(&["a"], &["x"]);
    assert_eq!(asks.next(now, &row, none), vec![key("a")]);
    asks.missed(&key("a"), now);
    assert_eq!(asks.next(now, &row, none), vec![key("x")]);
}

#[test]
fn forgetting_a_document_lets_what_could_not_be_drawn_of_it_draw_again() {
    let (mut asks, now) = (Asks::default(), Instant::now());
    let row = cards(&["a"], &[]);
    assert_eq!(asks.next(now, &row, none).len(), 1);
    asks.missed(&key("a"), now);
    assert_eq!(asks.next(now, &row, none), Vec::new());
    asks.forget("a");
    assert_eq!(asks.next(now, &row, none), vec![key("a")]);
}

#[test]
fn the_wake_is_the_nearest_retry_or_timeout() {
    let (mut asks, now) = (Asks::default(), Instant::now());
    let row = cards(&["a"], &[]);
    assert_eq!(asks.wake_in(now), None);
    assert_eq!(asks.next(now, &row, none), vec![key("a")]);
    asks.missed(&key("a"), now);
    assert_eq!(asks.wake_in(now), Some(RETRY_AFTER));
    assert_eq!(
        asks.wake_in(now + Duration::from_secs(10)),
        Some(RETRY_AFTER.saturating_sub(Duration::from_secs(10)))
    );
}
