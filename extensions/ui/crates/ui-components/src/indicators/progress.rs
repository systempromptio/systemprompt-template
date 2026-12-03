//! The linear progress bar: a quiet filled track and an accent fill, named
//! for readers and captioned on screen only when the caller asks.

use crate::button::control_fill;
use crate::theme::Tokens;
use crate::theme::rune::{El, LoopSpec, col, el, row, text};
use crate::theme::rune_kit::ProgressMetrics;

// Why: the indeterminate segment is a quarter of the track and sweeps from
// one segment-width before the track's start to past its end, so it enters
// and leaves the track whole; offsets are fractions of the segment's width.
const SWEEP_SEGMENT: f32 = 0.25;
const SWEEP_FROM: [f32; 2] = [-1.0, 0.0];
const SWEEP_TO: [f32; 2] = [4.0, 0.0];

/// A thin progress bar: a fraction from 0 to 1, or indeterminate (busy).
///
/// The label is the bar's accessible name; it is drawn above the track only
/// with [`ProgressBar::caption`].
#[derive(Debug)]
pub struct ProgressBar {
    key: String,
    fraction: Option<f32>,
    label: Option<String>,
    caption: bool,
}

impl ProgressBar {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            fraction: None,
            label: None,
            caption: false,
        }
    }

    #[must_use]
    pub const fn fraction(mut self, fraction: f32) -> Self {
        self.fraction = Some(fraction);
        self
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    // Why: draws the label above the track as a muted caption; without it
    // the label names the bar for readers and nothing is drawn.
    #[must_use]
    pub const fn caption(mut self) -> Self {
        self.caption = true;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let height = k
            .metrics
            .progress
            .unwrap_or_else(|| ProgressMetrics::kit(k))
            .height;
        let radius = t.layout.radius_full;
        let mut root = col()
            .key(self.key)
            .role("progressbar")
            .w_full()
            .gap(t.layout.space.xxs)
            .busy(self.fraction.is_none());
        if let Some(label) = self.label {
            if self.caption {
                root = root.child(
                    text(label.clone())
                        .key("caption")
                        .font(k.ty.text_small)
                        .color(k.c.text_muted)
                        .truncate()
                        .a11y_hidden(),
                );
            }
            root = root.label(label);
        }
        if let Some(value) = self.fraction {
            let value = value.clamp(0.0, 1.0);
            root = root
                .range_value(f64::from(value), 0.0, 1.0)
                .a11y_value(format!("{}%", (value * 100.0).round()));
        }
        // Why: the fill is the primary button's ground (rune-kit's submit
        // fill), so progress reads in the one accent the window acts in.
        let fill = el()
            .key("fill")
            .h_full()
            .radius(radius)
            .fill(k.c.bg_icon_button_contrast);
        let fill = match self.fraction {
            Some(value) => fill.w_frac(value.clamp(0.0, 1.0)),
            None => fill.w_frac(SWEEP_SEGMENT).looping(LoopSpec::slide(
                f64::from(t.motion.pulse_period),
                SWEEP_FROM,
                SWEEP_TO,
            )),
        };
        // Why: the track is a filled groove with no outline, the opaque
        // control fill, so it cannot be read as an empty text field.
        let track = row()
            .key("track")
            .w_full()
            .h(height)
            .radius(radius)
            .fill(control_fill(t))
            .clip_rounded(radius)
            .a11y_hidden()
            .child(fill);
        root.child(track)
    }
}
