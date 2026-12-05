//! A metrics body: the section's tiles as the kit's stat tiles, each value
//! in the words a table cell shows and its change toned by the direction the
//! agent called good.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::stat_tiles::{Delta, DeltaTone, StatTiles, Tile as KitTile};
use systemprompt_ui_components::table;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::artifact::{Polarity, Tile};

use super::convert;
use super::keys::part_key;

pub(super) fn metrics(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    stem: &str,
    tiles: &[Tile],
) -> El {
    let key = part_key(stem, "metrics");
    let kit = tiles
        .iter()
        .enumerate()
        .map(|(i, tile)| kit_tile(locale, &key, i, tile))
        .collect();
    StatTiles::new(key, kit).build(t, size, locale)
}

pub(super) fn kit_tile(locale: Locale, key: &str, i: usize, tile: &Tile) -> KitTile {
    let mut out = KitTile::new(
        format!("{key}-tile-{i}"),
        tile.label.clone(),
        convert::cell(locale, &tile.value),
    );
    if let Some(unit) = &tile.unit {
        out = out.unit(unit.clone());
    }
    if let Some(change) = tile.delta {
        out = out.delta(delta(change, tile.good_when));
    }
    out
}

#[must_use]
pub(super) fn delta(change: f64, good_when: Option<Polarity>) -> Delta {
    let shown = if change > 0.0 {
        format!("+{}", table::figure(change))
    } else {
        table::figure(change)
    };
    Delta {
        change,
        shown,
        tone: tone(change, good_when),
    }
}

#[must_use]
pub(super) fn tone(change: f64, good_when: Option<Polarity>) -> DeltaTone {
    let rising = change > 0.0;
    match good_when {
        None => DeltaTone::Neutral,
        Some(_) if change.abs() < f64::EPSILON => DeltaTone::Neutral,
        Some(Polarity::Higher) if rising => DeltaTone::Good,
        Some(Polarity::Lower) if !rising => DeltaTone::Good,
        Some(_) => DeltaTone::Bad,
    }
}
