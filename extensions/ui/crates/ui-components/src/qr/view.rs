//! A QR code drawn: dark modules on a light square with the quiet zone
//! around them, named for assistive tech, with a slot beside it for the
//! caller's copy action.

use super::strings::QrWords;
use super::{QUIET_MODULES, QrMatrix};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, el, row};
use crate::typography::caption;

/// A QR code of a payload, with an optional action under it.
pub struct QrView {
    key: String,
    payload: String,
    label: Option<String>,
    module: Option<f32>,
    locale: Locale,
    class: SizeClass,
    action: Option<El>,
}

impl QrView {
    pub fn new(key: impl Into<String>, payload: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            payload: payload.into(),
            label: None,
            module: None,
            locale: Locale::En,
            class: SizeClass::Regular,
            action: None,
        }
    }

    // Why: what the code is for, read out in its place ("Pairing code").
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    // Why: the side of one module, a spacing token the caller picks.
    #[must_use]
    pub const fn module(mut self, side: f32) -> Self {
        self.module = Some(side);
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    // Why: the copy action (a button the caller wires to its clipboard).
    #[must_use]
    pub fn action(mut self, action: El) -> Self {
        self.action = Some(action);
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let label = self
            .label
            .unwrap_or_else(|| QrWords::Label.text(self.locale).to_owned());
        let mut group = col()
            .key(self.key.clone())
            .role("group")
            .label(label.clone())
            .gap(t.layout.space.sm)
            .items_center();
        let code = QrMatrix::encode(&self.payload).map_or_else(
            || {
                caption(t, self.class, QrWords::TooLong.text(self.locale))
                    .key(format!("{}-too-long", self.key))
                    .color(t.kit.c.danger.fg)
                    .role("alert")
            },
            |matrix| {
                grid(t, &matrix, self.module.unwrap_or(t.layout.space.xs))
                    .key(format!("{}-code", self.key))
                    .role("img")
                    .label(label)
            },
        );
        group = group.child(code);
        if let Some(action) = self.action {
            group = group.child(action);
        }
        group
    }
}

impl std::fmt::Debug for QrView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QrView")
            .field("key", &self.key)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

fn grid(t: &Tokens, matrix: &QrMatrix, side: f32) -> El {
    let c = &t.kit.c;
    let quiet = side * f32::from(u8::try_from(QUIET_MODULES).unwrap_or(u8::MAX));
    let span = |n: usize| side * f32::from(u16::try_from(n).unwrap_or(u16::MAX));
    let rows = (0..matrix.width()).map(|y| {
        let mut line = row().h(side).w(span(matrix.width())).a11y_hidden();
        let mut at = 0;
        for (start, len) in matrix.runs(y) {
            if start > at {
                line = line.child(el().w(span(start - at)).h(side));
            }
            line = line.child(el().w(span(len)).h(side).fill(c.black));
            at = start + len;
        }
        line
    });
    col().fill(c.white).padding(quiet).children(rows)
}
