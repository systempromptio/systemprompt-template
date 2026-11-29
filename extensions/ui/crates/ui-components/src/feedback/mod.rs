//! Tones shared by the status surfaces, and the inline banner across the top
//! of a view or panel.

use crate::layout::hairline;
use crate::theme::Tokens;
use crate::theme::rune::{Color, El, col, row, text};
use crate::theme::rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant};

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

type Attach<T> = Box<dyn FnOnce(T) -> T>;

/// A message across the top of a view or panel: a tone, an optional title,
/// an optional action and an optional dismiss button. Every string is the
/// caller's.
pub struct Banner {
    key: String,
    tone: Tone,
    title: Option<String>,
    message: String,
    action: Option<(String, Attach<Button>)>,
    dismiss: Option<(String, Attach<IconButton>)>,
}

impl Banner {
    pub fn new(key: impl Into<String>, tone: Tone, message: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            tone,
            title: None,
            message: message.into(),
            action: None,
            dismiss: None,
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn action<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Box::new(move |b: Button| b.on_press(f))));
        self
    }

    #[must_use]
    pub fn dismiss<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.dismiss = Some((label.into(), Box::new(move |b: IconButton| b.on_press(f))));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let tone = self.tone.colors(t);
        let name = self.title.clone().unwrap_or_else(|| self.message.clone());
        let mut copy = col()
            .key("copy")
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .gap(s.xxs);
        if let Some(title) = self.title {
            copy = copy.child(
                text(title)
                    .key("title")
                    .font(k.ty.ui_medium)
                    .color(k.c.text_base)
                    .a11y_hidden(),
            );
        }
        copy = copy.child(
            text(self.message.clone())
                .key("message")
                .font(k.ty.ui)
                .color(tone.fg)
                .wrap()
                .w_full()
                .a11y_hidden(),
        );
        let mut root = row()
            .key(self.key)
            .role(self.tone.role())
            .label(name)
            .description(self.message)
            .w_full()
            .padding(s.md)
            .gap(s.sm)
            .center_y()
            .radius(k.radius.md)
            .fill(tone.bg)
            .border(hairline(t), tone.border)
            .child(copy);
        if let Some((label, attach)) = self.action {
            let button = Button::new(label)
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small);
            root = root.child(attach(button).build(k).key("action"));
        }
        if let Some((label, attach)) = self.dismiss {
            let button = IconButton::new(k.glyph.close)
                .variant(IconButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .label(label);
            root = root.child(attach(button).build(k).key("dismiss"));
        }
        root
    }
}
