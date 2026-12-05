//! The columns per size class, the tone of a change and a tile's summary.

use super::{Delta, DeltaTone, StatTiles, Tile};
use crate::locale::Locale;
use crate::size_class::SizeClass;

fn delta(change: f64, shown: &str, tone: DeltaTone) -> Delta {
    Delta {
        change,
        shown: shown.into(),
        tone,
    }
}

#[test]
fn columns_follow_the_size_class() {
    assert_eq!(StatTiles::columns(SizeClass::Compact, 6), 2);
    assert_eq!(StatTiles::columns(SizeClass::Regular, 6), 3);
    assert_eq!(StatTiles::columns(SizeClass::Wide, 6), 4);
}

#[test]
fn columns_never_exceed_the_tiles_and_are_never_none() {
    assert_eq!(StatTiles::columns(SizeClass::Wide, 2), 2);
    assert_eq!(StatTiles::columns(SizeClass::Regular, 1), 1);
    assert_eq!(StatTiles::columns(SizeClass::Wide, 0), 1);
}

#[test]
fn the_tone_follows_the_sign_and_which_way_is_better() {
    assert_eq!(DeltaTone::of(2.0, true), DeltaTone::Good);
    assert_eq!(DeltaTone::of(-2.0, true), DeltaTone::Bad);
    assert_eq!(DeltaTone::of(2.0, false), DeltaTone::Bad);
    assert_eq!(DeltaTone::of(-2.0, false), DeltaTone::Good);
    assert_eq!(DeltaTone::of(0.0, true), DeltaTone::Neutral);
    assert_eq!(DeltaTone::of(f64::NAN, true), DeltaTone::Neutral);
}

#[test]
fn a_summary_without_a_delta_or_unit_is_label_and_value() {
    let tile = Tile::new("k", "Requests", "1,204");
    assert_eq!(tile.summary(Locale::En), "Requests. 1,204");
}

#[test]
fn a_summary_carries_the_unit_and_the_change() {
    let tile = Tile::new("k", "Spend", "42")
        .unit("USD")
        .delta(delta(-3.0, "-3%", DeltaTone::Good));
    assert_eq!(tile.summary(Locale::En), "Spend. 42 USD, -3%, better");
    let worse = Tile::new("k", "Errors", "9").delta(delta(4.0, "+4", DeltaTone::Bad));
    assert_eq!(worse.summary(Locale::Nl), "Errors. 9, +4, slechter");
}

#[test]
fn a_neutral_change_adds_no_word() {
    let tile = Tile::new("k", "Latency", "80 ms").delta(delta(0.0, "0%", DeltaTone::Neutral));
    assert_eq!(tile.summary(Locale::Fr), "Latency. 80 ms, 0%");
}
