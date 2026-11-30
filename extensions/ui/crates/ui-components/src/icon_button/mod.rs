//! A square icon-only button on rune-kit's `IconButton`. An icon says nothing
//! to a screen reader, so the label is required; a toggle (a pinned sidebar,
//! a bold mark) exposes its pressed state, a menu trigger its expanded one.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, Icon};
use systemprompt_ui_theme::rune_kit::{IconButton, IconButtonVariant, State};

use crate::button::ButtonSize;

/// How much an icon button stands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IconButtonKind {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Muted,
}

/// What an icon button shows. The caller owns it and the press handler.
#[derive(Clone)]
pub struct IconButtonProps {
    key: String,
    icon: &'static Icon,
    label: String,
    kind: IconButtonKind,
    size: ButtonSize,
    disabled: bool,
    pressed: Option<bool>,
    expanded: Option<bool>,
    shown: State,
}

impl IconButtonProps {
    pub fn new(key: impl Into<String>, icon: &'static Icon, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            icon,
            label: label.into(),
            kind: IconButtonKind::default(),
            size: ButtonSize::default(),
            disabled: false,
            pressed: None,
            expanded: None,
            shown: State::Rest,
        }
    }

    pub const fn kind(mut self, kind: IconButtonKind) -> Self {
        self.kind = kind;
        self
    }

    pub const fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub const fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub const fn shown(mut self, shown: State) -> Self {
        self.shown = shown;
        self
    }

    pub fn view<S: 'static>(&self, tokens: &Tokens, on_press: impl Fn(&mut S) + 'static) -> El {
        let mut button = IconButton::new(self.icon)
            .label(self.label.clone())
            .variant(variant(self.kind))
            .control_size(self.size.control())
            .state(self.shown)
            .disabled(self.disabled)
            .on_press(on_press);
        if let Some(open) = self.expanded {
            button = button.expanded(open);
        }
        let mut el = button.build(&tokens.kit).key(self.key.clone());
        if let Some(on) = self.pressed {
            el = el.checked(on);
        }
        if self.disabled {
            return el;
        }
        crate::motion::pressable(tokens, crate::focus::ring(tokens, el))
    }
}

const fn variant(kind: IconButtonKind) -> IconButtonVariant {
    match kind {
        IconButtonKind::Primary => IconButtonVariant::Submit,
        IconButtonKind::Secondary => IconButtonVariant::Neutral,
        IconButtonKind::Ghost => IconButtonVariant::Ghost,
        IconButtonKind::Muted => IconButtonVariant::GhostMuted,
    }
}
