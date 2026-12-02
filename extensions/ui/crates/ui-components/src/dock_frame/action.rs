//! The frame's actions: what each reads as (one primary, the secondaries,
//! the quiet ones), and how it is built on the kit's button with its kind's
//! skin, its accessible name and its keys in the tooltip.

use crate::button::{self, ButtonKind};
use crate::motion;
use crate::shortcut::{self, Platform};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::El;
use crate::theme::rune_kit::ControlSize;

type Attach = Box<dyn FnOnce(El) -> El>;

/// How an action reads: the one filled action, a neutral one, or a quiet
/// one with no fill until it is hovered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, PartialOrd, Ord)]
pub enum FrameActionKind {
    Primary,
    #[default]
    Secondary,
    Quiet,
}

impl FrameActionKind {
    const fn button(self) -> ButtonKind {
        match self {
            Self::Primary => ButtonKind::Primary,
            Self::Secondary => ButtonKind::Secondary,
            Self::Quiet => ButtonKind::Ghost,
        }
    }
}

/// One button of the frame. `busy` disables it and marks it busy while
/// its answer is in flight; `name` is its accessible name where the label
/// alone is too short to say what it acts on.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct FrameAction {
    key: String,
    label: String,
    name: Option<String>,
    keys: Option<&'static str>,
    pub(super) kind: FrameActionKind,
    disabled: bool,
    busy: bool,
    press: Option<Attach>,
}

impl FrameAction {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            name: None,
            keys: None,
            kind: FrameActionKind::Secondary,
            disabled: false,
            busy: false,
            press: None,
        }
    }

    #[must_use]
    pub const fn kind(mut self, kind: FrameActionKind) -> Self {
        self.kind = kind;
        self
    }

    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    // Why: the binding, in the kit's neutral notation, named in the
    // tooltip; never drawn inside the button (native bar N3).
    #[must_use]
    pub const fn keys(mut self, keys: &'static str) -> Self {
        self.keys = Some(keys);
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

    // Why: at Compact every action is a touch target; on a desktop it is
    // the kit's regular control.
    pub(super) fn build(self, t: &Tokens, size: SizeClass) -> El {
        let off = self.disabled || self.busy;
        let kind = self.kind.button();
        let built = button::kit_button(t, kind, self.label.clone())
            .control_size(ControlSize::Regular)
            .disabled(off)
            .build(&t.kit);
        let name = self.name.unwrap_or_else(|| self.label.clone());
        let mut el = button::skin(t, kind, built)
            .key(self.key)
            .label(name.clone())
            .busy(self.busy)
            .help(name);
        if let Some(spec) = self.keys {
            el = el.help_keys(shortcut::keys(spec, Platform::current()));
        }
        if size.is_compact() {
            el = el.min_h(size.rows(t).hit);
        }
        // Why: a focused action takes Return as its own press (Space already
        // is), so Enter never falls through to the dock's region and its
        // primary while focus sits on, say, Deny.
        match self.press.filter(|_| !off) {
            Some(press) => motion::pressable(t, press(el).press_on_return()),
            None => el,
        }
    }
}
