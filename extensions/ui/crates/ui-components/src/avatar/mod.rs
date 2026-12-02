//! The avatar: a rounded square in a stable tint with one initial, for an
//! agent, a session or a person.
//!
//! The tint comes from the phone's avatar roles by id, so the same agent keeps
//! its colour on every row, and the initial is drawn in the light ink that
//! reads on every tint. It is a picture of a name the row already says, so it
//! is hidden from readers.

use crate::contrast::{self, first_reaching};
use crate::theme::Tokens;
use crate::theme::rune::{El, TextStyle, el, text};

/// One avatar. `id` picks the tint, `name` gives the initial.
#[derive(Debug, Clone, PartialEq)]
pub struct Avatar {
    id: String,
    name: String,
    side: Option<f32>,
}

impl Avatar {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            side: None,
        }
    }

    // Why: the default side is a phone row's: the space scale's large step
    // and its smallest one, 28 points in the house brand.
    #[must_use]
    pub const fn default_side(t: &Tokens) -> f32 {
        t.layout.space.lg + t.layout.space.xxs
    }

    #[must_use]
    pub const fn side(mut self, side: f32) -> Self {
        self.side = Some(side);
        self
    }

    #[must_use]
    pub fn tint(t: &Tokens, id: &str) -> crate::theme::rune::Color {
        t.phone.avatar(id)
    }

    #[must_use]
    pub fn ink(t: &Tokens, id: &str) -> crate::theme::rune::Color {
        let tint = Self::tint(t, id);
        first_reaching(
            &[t.phone.send_fg, t.kit.c.text_inverse, t.kit.c.text_base],
            tint,
            contrast::NON_TEXT,
        )
    }

    pub fn build(self, t: &Tokens) -> El {
        let side = self.side.unwrap_or_else(|| Self::default_side(t));
        let font = TextStyle {
            weight: t.headings.title.weight,
            ..t.kit.ty.text_small
        };
        el().key("avatar")
            .size(side, side)
            .radius(t.layout.control_radius)
            .fill(Self::tint(t, &self.id))
            .center()
            .a11y_hidden()
            .child(
                text(initial(&self.name))
                    .key("initial")
                    .font(font)
                    .color(Self::ink(t, &self.id)),
            )
    }
}

#[must_use]
pub fn initial(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map_or_else(|| "·".to_owned(), |c| c.to_uppercase().collect())
}
