//! A short label on a tinted background, in one of the tones.

use crate::feedback::Tone;
use crate::layout::hairline;
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, icon, row, text};

/// A short status label. `pill` rounds it fully; `solid` fills it with the
/// tone's solid colour.
pub struct Badge {
    label: String,
    tone: Tone,
    icon: Option<&'static Icon>,
    pill: bool,
    solid: bool,
}

impl Badge {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            tone: Tone::Neutral,
            icon: None,
            pill: false,
            solid: false,
        }
    }

    #[must_use]
    pub const fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    #[must_use]
    pub const fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    #[must_use]
    pub const fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    #[must_use]
    pub const fn solid(mut self) -> Self {
        self.solid = true;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let c = self.tone.colors(t);
        let (fill, ink) = if self.solid {
            (c.solid, c.on_solid)
        } else {
            (c.bg, c.fg)
        };
        let radius = if self.pill {
            t.layout.radius_full
        } else {
            k.radius.xs
        };
        // Why: a badge is a static label; the status role is a live region
        // that a screen reader may announce on every change.
        let mut root = row()
            .role("text")
            .label(self.label.clone())
            .center()
            .gap(s.xxs)
            .px(s.xs)
            .radius(radius)
            .fill(fill);
        if !self.solid {
            root = root.border(hairline(t), c.border);
        }
        if let Some(glyph) = self.icon {
            root = root.child(icon(glyph, t.icons.sm).color(ink).a11y_hidden());
        }
        root.child(
            text(self.label)
                .font(k.ty.small_medium)
                .color(ink)
                .a11y_hidden(),
        )
    }
}
