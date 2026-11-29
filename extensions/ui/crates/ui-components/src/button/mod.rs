//! A labelled push button on rune-kit's `Button`: four kinds, three sizes, and
//! a busy state that keeps the label, draws a spinner beside it and drops the
//! press until the work ends.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, row, text};
use systemprompt_ui_theme::rune_kit::{Button, ButtonVariant, ControlSize, Spinner, State};

/// How much a button stands out among its neighbours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonKind {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
}

/// The height class of a button or an icon button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ButtonSize {
    pub(crate) const fn control(self) -> ControlSize {
        match self {
            Self::Small => ControlSize::Small,
            Self::Medium => ControlSize::Regular,
            Self::Large => ControlSize::Large,
        }
    }
}

/// What a button shows. The caller owns it and the press handler; the
/// element is rebuilt from it on every frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonProps {
    key: String,
    label: String,
    kind: ButtonKind,
    size: ButtonSize,
    disabled: bool,
    busy: bool,
    shown: State,
}

impl ButtonProps {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind: ButtonKind::default(),
            size: ButtonSize::default(),
            disabled: false,
            busy: false,
            shown: State::Rest,
        }
    }

    pub const fn kind(mut self, kind: ButtonKind) -> Self {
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

    pub const fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    // Why: a gallery story forces hover, press or focus; live input drives
    // them otherwise.
    pub const fn shown(mut self, shown: State) -> Self {
        self.shown = shown;
        self
    }

    pub fn view<S: 'static>(&self, tokens: &Tokens, on_press: impl Fn(&mut S) + 'static) -> El {
        let kit = &tokens.kit;
        let mut button = Button::new(self.label.clone())
            .variant(variant(self.kind))
            .control_size(self.size.control())
            .state(self.shown)
            .disabled(self.disabled);
        if self.busy {
            let spinner = Spinner::new()
                .size(tokens.icons.sm)
                .build(kit)
                .key("spinner");
            let label = self.label.clone();
            let gap = tokens.layout.space.xs;
            button = button.label_with(move |font, ink| {
                row()
                    .gap(gap)
                    .center_y()
                    .child(spinner)
                    .child(text(label).font(font).color(ink))
            });
        } else {
            button = button.on_press(on_press);
        }
        let el = button.build(kit).key(self.key.clone()).busy(self.busy);
        if self.disabled || self.busy {
            return el;
        }
        crate::motion::pressable(tokens, el)
    }
}

const fn variant(kind: ButtonKind) -> ButtonVariant {
    match kind {
        ButtonKind::Primary => ButtonVariant::Submit,
        ButtonKind::Secondary => ButtonVariant::Neutral,
        ButtonKind::Ghost => ButtonVariant::Ghost,
        ButtonKind::Danger => ButtonVariant::Danger,
    }
}
