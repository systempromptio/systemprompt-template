//! The tiles drawn: each a card, laid out in rows of equal columns, the last
//! row padded so a short row keeps its tiles' width.

use super::{DeltaTone, StatTiles, Tile};
use crate::card::Card;
use super::Trend;
use crate::chip::{Chip, ChipTone};
use crate::locale::Locale;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, col, el, row};
use crate::theme::rune_kit::glyphs::{CHEVRON_DOWN, CHEVRON_UP, MINUS};

const fn chip_tone(tone: DeltaTone) -> ChipTone {
    match tone {
        DeltaTone::Good => ChipTone::Success,
        DeltaTone::Bad => ChipTone::Danger,
        DeltaTone::Neutral => ChipTone::Neutral,
    }
}

const fn glyph(trend: Trend) -> &'static Icon {
    match trend {
        Trend::Up => &CHEVRON_UP,
        Trend::Down => &CHEVRON_DOWN,
        Trend::Flat => &MINUS,
    }
}

impl Tile {
    pub fn build(&self, t: &Tokens, _size: SizeClass, locale: Locale) -> El {
        let mut card = Card::new(self.key.clone())
            .title(self.label.clone(), None)
            .figure(self.figure());
        if let Some(delta) = &self.delta {
            card = card.child(
                Chip::new(format!("{}-delta", self.key), delta.shown.clone())
                    .tone(chip_tone(delta.tone))
                    .glyph(glyph(Trend::of(delta.change)))
                    .build(t),
            );
        }
        card.build(t).label(self.summary(locale))
    }
}

impl StatTiles {
    pub fn build(self, t: &Tokens, size: SizeClass, locale: Locale) -> El {
        let s = &t.layout.space;
        let across = Self::columns(size, self.tiles.len());
        let mut grid = col().key(self.key.clone()).role("group").w_full().gap(s.md);
        for (r, chunk) in self.tiles.chunks(across).enumerate() {
            let mut line = row()
                .key(format!("{}-row-{r}", self.key))
                .w_full()
                .items_stretch()
                .gap(s.md);
            for (c, tile) in chunk.iter().enumerate() {
                let mut tile = tile.clone();
                tile.key = format!("{}-tile-{}", self.key, r * across + c);
                line = line.child(
                    col()
                        .w(s.none)
                        .grow(1.0)
                        .shrink()
                        .min_w(s.none)
                        .child(tile.build(t, size, locale).grow(1.0)),
                );
            }
            for _ in chunk.len()..across {
                line = line.child(el().w(s.none).grow(1.0).shrink().min_w(s.none));
            }
            grid = grid.child(line);
        }
        grid
    }
}
