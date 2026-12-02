//! Progress and status marks: a spinner, a progress bar and a status dot that
//! pulses while work is live.

use crate::feedback::Tone;
use crate::theme::Tokens;
use crate::theme::rune::{Color, El, Icon, LoopSpec, el, icon, row};
use crate::theme::rune_kit::Progress;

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

/// The one indeterminate indicator: a third of a ring turning on the theme's
/// loop period over a faint full ring.
///
/// Under reduced motion it is three still dots, which read as waiting without
/// implying travel. Busy in the tree either way.
#[derive(Debug)]
pub struct Spinner {
    label: Option<String>,
    accent: bool,
    ink: Option<Color>,
    size: SpinnerSize,
    reduced: bool,
}

/// A spinner's side: small beside a caption or inside a button's label,
/// medium beside body copy, large on its own in an empty pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SpinnerSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl SpinnerSize {
    // Why: The side in points: the theme's step under its small glyph for a
    // small spinner (12 in the house brand), its medium glyph (16), and its
    // large one (20).
    #[must_use]
    pub fn side(self, t: &Tokens) -> f32 {
        match self {
            Self::Small => t.icons.md - t.layout.space.xxs,
            Self::Medium => t.icons.md,
            Self::Large => t.icons.lg,
        }
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

// Why: the track is a hint of the ring the arc travels, well under the arc.
const TRACK_OPACITY: f32 = 0.2;
// Why: a still dot's diameter and gap as fractions of the spinner's side,
// so three dots and two gaps fill the middle of the box.
const DOT_OF_SIDE: f32 = 0.2;
const DOT_GAP_OF_SIDE: f32 = 0.1;

static RING: Icon = Icon {
    name: "sp-spinner-ring",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="6.5" stroke="currentColor" stroke-width="2" fill="none"/>"#,
};

// Why: a third of the ring from twelve o'clock clockwise, round capped.
static ARC: Icon = Icon {
    name: "sp-spinner-arc",
    view: 16.0,
    body: r#"<path d="M8 1.5A6.5 6.5 0 0 1 13.63 11.25" stroke="currentColor" stroke-width="2" stroke-linecap="round" fill="none"/>"#,
};

impl Spinner {
    pub const fn new() -> Self {
        Self {
            label: None,
            accent: false,
            ink: None,
            size: SpinnerSize::Medium,
            reduced: false,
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

    // Why: the ink of the label a spinner stands in, inside a button.
    #[must_use]
    pub const fn ink(mut self, ink: Color) -> Self {
        self.ink = Some(ink);
        self
    }

    #[must_use]
    pub const fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    // Why: pass `Cx::is_reduced_motion`: the spinner then draws still dots.
    #[must_use]
    pub const fn reduced_motion(mut self, reduced: bool) -> Self {
        self.reduced = reduced;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let ink = match (self.ink, self.accent) {
            (Some(ink), _) => ink,
            (None, true) => k.c.icon_accent,
            (None, false) => k.c.icon_muted,
        };
        let side = self.size.side(t);
        let none = t.layout.space.none;
        let e = el()
            .role("progressbar")
            .size(side, side)
            .busy(true)
            .center();
        let e = if self.reduced {
            e.child(dots(side, ink))
        } else {
            e.child(
                icon(&RING, side)
                    .absolute(none, none)
                    .color(ink)
                    .opacity(TRACK_OPACITY),
            )
            .child(
                icon(&ARC, side)
                    .key("arc")
                    .absolute(none, none)
                    .color(ink)
                    .looping(LoopSpec::rotation(f64::from(t.motion.pulse_period))),
            )
        };
        match self.label {
            Some(label) => e.label(label),
            None => e,
        }
    }
}

fn dots(side: f32, ink: Color) -> El {
    let dot = side * DOT_OF_SIDE;
    row()
        .key("dots")
        .gap(side * DOT_GAP_OF_SIDE)
        .center_y()
        .a11y_hidden()
        .children((0..3).map(|i| {
            el().key(format!("dot-{i}"))
                .size(dot, dot)
                .radius(dot)
                .fill(ink)
        }))
}

/// A thin progress bar: a fraction from 0 to 1, or indeterminate (busy).
#[derive(Debug)]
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
#[derive(Debug)]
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
