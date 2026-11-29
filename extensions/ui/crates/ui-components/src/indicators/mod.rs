//! Progress and status marks: a spinner, a progress bar and a status dot that
//! pulses while work is live.

use crate::feedback::Tone;
use crate::theme::Tokens;
use crate::theme::rune::{El, LoopSpec, el};
use crate::theme::rune_kit::{Progress, Spinner as KitSpinner};

// Why: the dimmest point of the activity pulse, as a fraction of full
// opacity; the pulse's period is the theme's `pulse` loop token.
const PULSE_FLOOR: f32 = 0.4;

pub(crate) fn pulse(t: &Tokens) -> LoopSpec {
    LoopSpec::opacity(
        f64::from(t.motion.pulse_period),
        f64::from(t.layout.space.none),
        PULSE_FLOOR,
        1.0,
    )
}

/// An indeterminate spinner, busy in the tree. Rune holds it still under
/// reduced motion.
pub struct Spinner {
    label: Option<String>,
    accent: bool,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    pub const fn new() -> Self {
        Self {
            label: None,
            accent: false,
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn accent(mut self) -> Self {
        self.accent = true;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let ink = if self.accent {
            k.c.icon_accent
        } else {
            k.c.icon_muted
        };
        let e = KitSpinner::new()
            .size(t.icons.md)
            .color(ink)
            .build(k)
            .busy(true);
        match self.label {
            Some(label) => e.label(label),
            None => e,
        }
    }
}

/// A thin progress bar: a fraction from 0 to 1, or indeterminate (busy).
pub struct ProgressBar {
    key: String,
    fraction: Option<f32>,
    label: Option<String>,
}

impl ProgressBar {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            fraction: None,
            label: None,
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

    pub fn build(self, t: &Tokens) -> El {
        let mut bar = Progress::new(self.fraction);
        if let Some(label) = self.label {
            bar = bar.label(label);
        }
        bar.build(&t.kit)
            .key(self.key)
            .busy(self.fraction.is_none())
    }
}

/// A small dot in a tone for a status (connected, syncing, failed). With
/// `pulse` it breathes on the theme's pulse loop and reads as busy.
pub struct StatusDot {
    key: String,
    label: String,
    tone: Tone,
    pulse: bool,
}

impl StatusDot {
    pub fn new(key: impl Into<String>, tone: Tone, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            tone,
            pulse: false,
        }
    }

    #[must_use]
    pub const fn pulse(mut self, pulse: bool) -> Self {
        self.pulse = pulse;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let size = t.layout.space.sm;
        let dot = el()
            .key(self.key)
            .role("status")
            .label(self.label)
            .size(size, size)
            .radius(t.layout.radius_full)
            .fill(self.tone.colors(t).solid)
            .busy(self.pulse);
        if self.pulse {
            dot.looping(pulse(t))
        } else {
            dot
        }
    }
}
