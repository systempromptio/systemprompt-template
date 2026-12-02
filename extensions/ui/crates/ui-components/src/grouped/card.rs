//! A grouped card: rows on the card surface with the rule between them
//! inset past their leading element, clipped to the card's corner.

use crate::theme::Tokens;
use crate::theme::rune::{Color, El, col, el, row};

/// Rows on one card, the rule between them inset past their leading
/// element.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct GroupedCard {
    key: String,
    rows: Vec<El>,
    inset: f32,
    fill: Option<Color>,
}

impl GroupedCard {
    pub fn new(key: impl Into<String>, inset: f32) -> Self {
        Self {
            key: key.into(),
            rows: Vec::new(),
            inset,
            fill: None,
        }
    }

    #[must_use]
    pub fn rows(mut self, rows: impl IntoIterator<Item = El>) -> Self {
        self.rows.extend(rows);
        self
    }

    #[must_use]
    pub const fn fill(mut self, fill: Color) -> Self {
        self.fill = Some(fill);
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let p = &t.phone;
        let radius = t.kit.radius.md;
        let mut card = col()
            .key(self.key)
            .w_full()
            .fill(self.fill.unwrap_or(p.grouped_card))
            .radius(radius)
            .clip_rounded(radius);
        for (i, item) in self.rows.into_iter().enumerate() {
            if i > 0 {
                card = card.child(
                    row()
                        .key(format!("rule-{i}"))
                        .w_full()
                        .pl(self.inset)
                        .a11y_hidden()
                        .child(el().h(t.layout.hairline).grow(1.0).fill(p.row_divider)),
                );
            }
            card = card.child(item);
        }
        card
    }
}
