//! A dialog's footer actions: what each reads as, and how it is built on the
//! kit's button with its kind's shape.

use super::Attach;
use crate::button::{self, ButtonKind};
use crate::motion;
use crate::theme::Tokens;
use crate::theme::rune::El;
use crate::theme::rune_kit::ControlSize;

/// How a footer action reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum ActionKind {
    #[default]
    Secondary,
    Primary,
    Danger,
}

impl ActionKind {
    const fn button(self) -> ButtonKind {
        match self {
            Self::Secondary => ButtonKind::Secondary,
            Self::Primary => ButtonKind::Primary,
            Self::Danger => ButtonKind::Danger,
        }
    }
}

/// A footer button of a dialog. `busy` disables it and marks it busy while
/// the action runs.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct DialogAction {
    key: String,
    label: String,
    pub(super) kind: ActionKind,
    disabled: bool,
    busy: bool,
    press: Option<Attach<El>>,
}

impl DialogAction {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind: ActionKind::Secondary,
            disabled: false,
            busy: false,
            press: None,
        }
    }

    #[must_use]
    pub const fn kind(mut self, kind: ActionKind) -> Self {
        self.kind = kind;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    #[must_use]
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |b: El| b.on_press(f)));
        self
    }

    pub(super) fn build(self, t: &Tokens, focus: bool) -> El {
        let off = self.disabled || self.busy;
        let built = button::kit_button(t, self.kind.button(), self.label)
            .control_size(ControlSize::Regular)
            .disabled(off)
            .build(&t.kit);
        let mut el = button::skin(t, self.kind.button(), built)
            .key(self.key)
            .busy(self.busy);
        if let Some(press) = self.press.filter(|_| !off) {
            el = motion::pressable(t, press(el));
        }
        if focus { el.autofocus() } else { el }
    }
}
