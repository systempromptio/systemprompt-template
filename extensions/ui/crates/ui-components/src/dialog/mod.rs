//! A modal dialog on rune-kit's dialog: title, description, body and footer
//! actions. Rune's modal stack traps focus while it is open, closes it on
//! Escape and returns focus to where it was; whether it is open is the
//! caller's.

use crate::motion;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row};
use crate::theme::rune_kit::{Button, ButtonVariant, ControlSize, Dialog as KitDialog};

type Attach<T> = Box<dyn FnOnce(T) -> T>;

/// How a footer action reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum ActionKind {
    #[default]
    Secondary,
    Primary,
    Danger,
}

/// A footer button of a dialog. `busy` disables it and marks it busy while
/// the action runs.
pub struct DialogAction {
    key: String,
    label: String,
    kind: ActionKind,
    disabled: bool,
    busy: bool,
    press: Option<Attach<Button>>,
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
        self.press = Some(Box::new(move |b: Button| b.on_press(f)));
        self
    }

    fn build(self, t: &Tokens) -> El {
        let variant = match self.kind {
            ActionKind::Primary => ButtonVariant::Submit,
            ActionKind::Secondary => ButtonVariant::Outline,
            ActionKind::Danger => ButtonVariant::Danger,
        };
        let mut button = Button::new(self.label)
            .variant(variant)
            .control_size(ControlSize::Regular)
            .disabled(self.disabled || self.busy);
        if let Some(press) = self.press {
            button = press(button);
        }
        button.build(&t.kit).key(self.key).busy(self.busy)
    }
}

/// Everything a dialog shows. Its content mounts in the overlay layer the
/// caller passes to [`crate::theme::rune_kit::root`].
pub struct Dialog {
    key: String,
    title: String,
    description: Option<String>,
    open: bool,
    body: Vec<El>,
    actions: Vec<DialogAction>,
    close_label: Option<String>,
    close_disabled: bool,
    click_outside: bool,
    close: Option<Attach<KitDialog>>,
}

impl Dialog {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            open: false,
            body: Vec::new(),
            actions: Vec::new(),
            close_label: None,
            close_disabled: false,
            click_outside: true,
            close: None,
        }
    }

    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    #[must_use]
    pub fn action(mut self, action: DialogAction) -> Self {
        self.actions.push(action);
        self
    }

    #[must_use]
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn close_disabled(mut self, disabled: bool) -> Self {
        self.close_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn click_outside(mut self, close: bool) -> Self {
        self.click_outside = close;
        self
    }

    #[must_use]
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        self.close = Some(Box::new(move |d: KitDialog| d.on_close(f)));
        self
    }

    pub fn build(self, t: &Tokens, layer: &mut Vec<El>) {
        let s = &t.layout.space;
        let footer_key = format!("{}-actions", self.key);
        let body_key = format!("{}-body", self.key);
        let mut dialog = KitDialog::new(self.key, self.title)
            .open(self.open)
            .fit()
            .click_outside(self.click_outside)
            .close_disabled(self.close_disabled);
        if let Some(description) = self.description {
            dialog = dialog.description(description);
        }
        if let Some(label) = self.close_label {
            dialog = dialog.close_label(label);
        }
        // Why: rune-kit pads the title and description but places children
        // flush with the dialog's edge, so the body gets the same inset.
        if !self.body.is_empty() {
            let body = col()
                .key(body_key)
                .w_full()
                .px(s.md)
                .pb(s.md)
                .gap(s.sm)
                .children(self.body);
            dialog = dialog.child(body);
        }
        if !self.actions.is_empty() {
            let footer = row()
                .key(footer_key)
                .w_full()
                .padding(s.lg)
                .gap(s.sm)
                .justify_end()
                .children(self.actions.into_iter().map(|a| a.build(t)));
            dialog = dialog.child(footer);
        }
        if let Some(close) = self.close {
            dialog = close(dialog);
        }
        let before = layer.len();
        dialog.build(&t.kit, layer);
        // Why: rune-kit mounts the scrim, then the centring layer that holds
        // the panel; the panel itself carries no presence transition, so
        // without these the dialog would pop in and vanish on close.
        if layer.len() == before + 2 {
            let surface = layer.pop().map(|l| motion::overlay(t, l, motion::centre()));
            let scrim = layer.pop().map(|s| frost(t, s));
            layer.extend(scrim);
            layer.extend(surface);
        }
    }
}

// Why: the scrim blurs the page behind the dialog. Under reduced
// transparency Rune skips the blur and the scrim's own translucent fill
// stays, so the page still reads as set back. The theme has no blur token;
// the space scale's small step stands in (listed in the hand-off).
fn frost(t: &Tokens, scrim: El) -> El {
    motion::backdrop(t, scrim.backdrop_blur(t.layout.space.sm))
}
