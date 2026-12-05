//! The grid drawn: a card per cell, each row's cells sharing the row's
//! width by their span, a short row padded so its cells keep their width.

use super::strings::DashboardWords;
use super::{DashboardGrid, Span};
use crate::card::Card;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, el, row};

impl DashboardGrid {
    pub fn build(self, t: &Tokens, size: SizeClass, locale: Locale) -> El {
        let s = &t.layout.space;
        let tracks = Self::tracks(size);
        let spans: Vec<Span> = self.cells.iter().map(|cell| cell.span).collect();
        let mut cells: Vec<Option<super::GridCell>> = self.cells.into_iter().map(Some).collect();
        let mut grid = col()
            .key(self.key.clone())
            .role("group")
            .label(DashboardWords::Label.text(locale))
            .w_full()
            .gap(s.md);
        for (r, indexes) in Self::place(&spans, tracks).into_iter().enumerate() {
            let mut line = row()
                .key(format!("{}-row-{r}", self.key))
                .w_full()
                .items_stretch()
                .gap(s.md);
            let mut used = 0;
            for index in indexes {
                let Some(cell) = cells.get_mut(index).and_then(Option::take) else {
                    continue;
                };
                let width = cell.span.width(tracks);
                used += width;
                let mut card = Card::new(cell.key);
                if let Some(title) = cell.title {
                    card = card.title(title, None);
                }
                line = line.child(
                    col()
                        .w(s.none)
                        .grow(width as f32)
                        .shrink()
                        .min_w(s.none)
                        .child(card.child(cell.body).build(t).grow(1.0)),
                );
            }
            if used < tracks {
                line = line.child(
                    el().w(s.none)
                        .grow((tracks - used) as f32)
                        .shrink()
                        .min_w(s.none),
                );
            }
            grid = grid.child(line);
        }
        grid
    }
}
