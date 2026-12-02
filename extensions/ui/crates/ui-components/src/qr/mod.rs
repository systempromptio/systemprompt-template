//! A QR code as a grid of modules, encoded from a string for phone pairing.

mod strings;
mod view;

pub use view::QrView;

use qrcode::{Color, EcLevel, QrCode};

#[cfg(test)]
mod tests;

// Why: the blank border the QR standard asks for on every side, in modules.
pub const QUIET_MODULES: usize = 4;

/// The square module grid a string encodes to, dark or light by place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    width: usize,
    dark: Vec<bool>,
}

impl QrMatrix {
    // Why: medium error correction, the level a phone camera reads off a
    // screen reliably; None when the text is too long for any version.
    #[must_use]
    pub fn encode(text: &str) -> Option<Self> {
        let code = QrCode::with_error_correction_level(text.as_bytes(), EcLevel::M).ok()?;
        Some(Self {
            width: code.width(),
            dark: code
                .to_colors()
                .into_iter()
                .map(|c| c == Color::Dark)
                .collect(),
        })
    }

    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    #[must_use]
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.width && self.dark[y * self.width + x]
    }

    // Why: a row drawn as its dark runs, each (start, length), so a row is
    // a handful of boxes rather than one per module.
    #[must_use]
    pub fn runs(&self, y: usize) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut x = 0;
        while x < self.width {
            if self.is_dark(x, y) {
                let start = x;
                while x < self.width && self.is_dark(x, y) {
                    x += 1;
                }
                out.push((start, x - start));
            } else {
                x += 1;
            }
        }
        out
    }
}
