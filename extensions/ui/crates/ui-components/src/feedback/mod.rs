//! The tones shared by the status surfaces: chips, notices, toasts and the
//! status dot.

use crate::theme::Tokens;
use crate::theme::rune::Color;

/// What a status surface reports: neutral, the brand accent, or a status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Tone {
    #[default]
    Neutral,
    Accent,
    Info,
    Success,
    Warning,
    Danger,
}

/// The colours of one tone: a tinted background, its text, its border, and
/// the solid mark with the ink that sits on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToneColors {
    pub bg: Color,
    pub fg: Color,
    pub border: Color,
    pub solid: Color,
    pub on_solid: Color,
}

impl Tone {
    pub fn colors(self, t: &Tokens) -> ToneColors {
        let c = &t.kit.c;
        let status = |s: &crate::theme::rune_kit::StateColors, on_solid| ToneColors {
            bg: s.bg,
            fg: s.fg,
            border: s.border,
            solid: s.icon,
            on_solid,
        };
        match self {
            Self::Neutral => ToneColors {
                bg: c.layer_02,
                fg: c.text_muted,
                border: c.border_base,
                solid: c.icon_muted,
                on_solid: c.text_inverse,
            },
            Self::Accent => ToneColors {
                bg: t.colors.accent_subtle,
                fg: c.text_accent,
                border: c.border_active,
                solid: c.bg_accent,
                on_solid: c.text_contrast,
            },
            Self::Info => status(&c.info, t.colors.info_on_solid),
            Self::Success => status(&c.success, t.colors.success_on_solid),
            Self::Warning => status(&c.warning, t.colors.warning_on_solid),
            Self::Danger => status(&c.danger, t.colors.danger_on_solid),
        }
    }

    // Why: a warning or a failure interrupts (ARIA alert); the rest are
    // announced politely (ARIA status).
    pub const fn role(self) -> &'static str {
        match self {
            Self::Warning | Self::Danger => "alert",
            _ => "status",
        }
    }
}
