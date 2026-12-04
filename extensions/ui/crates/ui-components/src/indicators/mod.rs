//! Progress and status marks: a spinner, a progress bar and a status dot that
//! pulses while work is live.

use crate::feedback::Tone;
use crate::theme::Tokens;
use crate::theme::rune::{Color, El, Icon, LoopSpec, el, icon, row};

mod progress;

pub use progress::ProgressBar;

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

// Why: A status dot's colour. Neutral is the off state: the theme's
// disabled text colour, a mid grey in both schemes that reads as turned off
// beside a lit dot, never the muted ink (near-black in light, near-white in
// dark). A lit tone is its solid mark while that reaches the text ratio on a
// card, else its text colour: the dot is smaller than a glyph, so it is held
// to the ratio its label is (the light info mark sat near 3.5 to 1).
#[must_use]
pub fn dot_ink(t: &Tokens, tone: Tone) -> Color {
    if tone == Tone::Neutral {
        return t.colors.text_disabled;
    }
    let colors = tone.colors(t);
    crate::contrast::first_reaching(
        &[colors.solid, colors.fg],
        t.kit.c.layer_01,
        crate::contrast::TEXT,
    )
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
            .fill(dot_ink(t, self.tone))
            .busy(self.pulse);
        if self.pulse {
            dot.looping(pulse(t))
        } else {
            dot
        }
    }
}
