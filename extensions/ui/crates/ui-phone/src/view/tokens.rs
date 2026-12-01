//! The tokens a frame draws with: the theme's scheme with its hairline at
//! one device pixel (1 / scale points), so a divider or a header rule is a
//! true hairline at the screen's scale rather than the glyph stroke the
//! theme carries.
//!
//! A scheme is copied once per theme and scale and kept for the life of the
//! process, so every frame after the first borrows the same tokens.

use std::sync::{Mutex, PoisonError};

use systemprompt_ui_components::theme::Tokens;

type Kept = (usize, u32, &'static Tokens);

static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

/// `base` with its hairline at one pixel of `scale`.
#[must_use]
pub fn with_hairline(base: &'static Tokens, scale: f32) -> &'static Tokens {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let hairline = scale.recip();
    if (base.layout.hairline - hairline).abs() <= f32::EPSILON {
        return base;
    }
    let from = std::ptr::from_ref(base).addr();
    let bits = scale.to_bits();
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, _, tokens)) = kept.iter().find(|(f, b, _)| *f == from && *b == bits) {
        return tokens;
    }
    let mut tokens = base.clone();
    tokens.layout.hairline = hairline;
    let tokens: &'static Tokens = Box::leak(Box::new(tokens));
    kept.push((from, bits, tokens));
    tokens
}
