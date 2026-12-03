//! A labelled checkbox on rune-kit's `Checkbox`, with the mixed state for a
//! parent whose children disagree.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::El;
use systemprompt_ui_theme::rune_kit::{Checkbox, State};

/// What a checkbox shows. The caller owns the checked value and flips it in
/// the toggle handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckboxProps {
    key: String,
    label: String,
    description: Option<String>,
    checked: bool,
    mixed: bool,
    disabled: bool,
    label_hidden: bool,
    shown: State,
}

impl CheckboxProps {
    pub fn new(key: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            description: None,
            checked,
            mixed: false,
            disabled: false,
            label_hidden: false,
            shown: State::Rest,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub const fn mixed(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    // Why: a box in a table row is named by its label to a reader and
    // draws the box alone.
    pub const fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    pub const fn shown(mut self, shown: State) -> Self {
        self.shown = shown;
        self
    }

    pub fn view<S: 'static>(&self, tokens: &Tokens, on_toggle: impl Fn(&mut S) + 'static) -> El {
        let mut checkbox = Checkbox::new(self.checked)
            .label(self.label.clone())
            .indeterminate(self.mixed)
            .state(self.shown)
            .disabled(self.disabled)
            .on_toggle(on_toggle);
        if self.label_hidden {
            checkbox = checkbox.hide_label();
        }
        if let Some(d) = &self.description {
            checkbox = checkbox.description(d.clone());
        }
        let el = checkbox.build(&tokens.kit).key(self.key.clone());
        if self.disabled {
            return el;
        }
        // Why: rune-kit rings the box itself in the focus border; a second
        // ring round the whole row would draw two.
        crate::motion::pressable(tokens, el)
    }
}
