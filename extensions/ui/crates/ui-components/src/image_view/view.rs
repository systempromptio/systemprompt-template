//! The image view drawn: a frame at the picture's ratio with the alt text or
//! the state's words in it, the caption under it. The frame is the image to
//! a reader and is named by the alt text.

use super::strings::ImageWords;
use super::{ImageState, ImageView};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::surface::{Elevation, Notch};
use crate::theme::Tokens;
use crate::theme::rune::{El, col, text};
use crate::typography::{TextRole, caption};

impl ImageView {
    pub fn build(self, t: &Tokens, size: SizeClass, locale: Locale) -> El {
        let s = &t.layout.space;
        let meta = TextRole::Meta.ink(t);
        let (words, name, ink, ground) = match self.state {
            ImageState::Loading => (
                ImageWords::Loading.text(locale).to_owned(),
                "state",
                meta,
                crate::skeleton::fill(t),
            ),
            ImageState::Ready { .. } => (
                self.alt.clone(),
                "alt",
                meta,
                crate::surface::fill(t, Elevation::Raised),
            ),
            ImageState::Failed => (
                ImageWords::Failed.text(locale).to_owned(),
                "state",
                t.kit.c.danger.fg,
                crate::surface::fill(t, Elevation::Raised),
            ),
            ImageState::Withheld => (
                ImageWords::Withheld.text(locale).to_owned(),
                "state",
                meta,
                crate::surface::fill(t, Elevation::Raised),
            ),
        };
        let mut inner = text(words)
            .key(format!("{}-{name}", self.key))
            .font(TextRole::Meta.style(t, size))
            .color(ink)
            .wrap();
        if matches!(self.state, ImageState::Ready { .. }) {
            inner = inner.a11y_hidden();
        }
        let frame = col()
            .key(self.key.clone())
            .role("img")
            .label(self.alt.clone())
            .w_full()
            .aspect_ratio(Self::ratio(self.state))
            .padding(s.md)
            .center()
            .fill(ground)
            .child(inner);
        let frame = frame
            .corners(crate::surface::corners(t, Notch::Medium))
            .continuous_corners();
        let mut figure = col()
            .key(format!("{}-figure", self.key))
            .w_full()
            .gap(s.xs)
            .child(frame);
        if let Some(line) = self.caption {
            figure = figure.child(caption(t, size, line).key(format!("{}-caption", self.key)));
        }
        figure
    }
}
