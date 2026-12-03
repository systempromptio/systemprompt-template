//! An on and off switch on rune-kit's `Switch`, for a setting that takes
//! effect at once. The thumb moves to its new side in the frame it is
//! toggled: the kit's control motion is instant (native bar, N1).

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::El;
use systemprompt_ui_theme::rune_kit::{State, Switch};

use crate::button::ButtonSize;

mod settings_row;

/// What a switch shows. The caller owns the on value and flips it in the
/// toggle handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchProps {
    key: String,
    label: String,
    description: Option<String>,
    on: bool,
    size: ButtonSize,
    disabled: bool,
    shown: State,
}

impl SwitchProps {
    pub fn new(key: impl Into<String>, label: impl Into<String>, on: bool) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            description: None,
            on,
            size: ButtonSize::default(),
            disabled: false,
            shown: State::Rest,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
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

    pub const fn shown(mut self, shown: State) -> Self {
        self.shown = shown;
        self
    }

    pub fn view<S: 'static>(&self, tokens: &Tokens, on_toggle: impl Fn(&mut S) + 'static) -> El {
        self.build(tokens, on_toggle, false)
    }

    // `bare` draws the control alone: its name and description stay for
    // assistive tech, and the caller lays the words out beside it.
    fn build<S: 'static>(
        &self,
        tokens: &Tokens,
        on_toggle: impl Fn(&mut S) + 'static,
        bare: bool,
    ) -> El {
        let mut switch = Switch::new(self.on)
            .label(self.label.clone())
            .control_size(self.size.control())
            .state(self.shown)
            .disabled(self.disabled)
            .on_toggle(on_toggle);
        if bare {
            switch = switch.hide_label();
        } else if let Some(d) = &self.description {
            switch = switch.description(d.clone());
        }
        let mut el = switch.build(&tokens.kit).key(self.key.clone());
        if bare && let Some(d) = &self.description {
            el = el.description(d.clone());
        }
        if self.disabled {
            return el;
        }
        crate::motion::pressable(tokens, crate::focus::ring(tokens, el))
    }
}
