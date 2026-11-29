//! A labelled group of radio buttons on rune-kit's `RadioGroup`: one choice
//! of a few, all visible. Arrow keys move the choice inside the group and Tab
//! leaves it, as the kit's focus group has it.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::El;
use systemprompt_ui_theme::rune_kit::{RadioGroup, RadioItem};

/// One choice in a radio group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioOption {
    label: String,
    description: Option<String>,
    disabled: bool,
}

impl RadioOption {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// What a radio group shows. The caller owns the selected index and sets it
/// in the select handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioGroupProps {
    key: String,
    label: String,
    description: Option<String>,
    options: Vec<RadioOption>,
    selected: Option<usize>,
    disabled: bool,
    invalid: bool,
}

impl RadioGroupProps {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        options: Vec<RadioOption>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            description: None,
            options,
            selected: None,
            disabled: false,
            invalid: false,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub const fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn view<S: 'static>(
        &self,
        tokens: &Tokens,
        on_select: impl Fn(&mut S, usize) + Clone + 'static,
    ) -> El {
        let mut group = RadioGroup::new()
            .label(self.label.clone())
            .disabled(self.disabled)
            .invalid(self.invalid);
        if let Some(d) = &self.description {
            group = group.description(d.clone());
        }
        for (i, option) in self.options.iter().enumerate() {
            let pick = on_select.clone();
            let mut item = RadioItem::new(option.label.clone(), self.selected == Some(i))
                .disabled(option.disabled)
                .on_select(move |s: &mut S| pick(s, i));
            if let Some(d) = &option.description {
                item = item.description(d.clone());
            }
            group = group.item(item);
        }
        // Why: the kit draws an invalid group in the danger colours but leaves
        // the group node's invalid flag unset, so a reader would not hear it.
        group
            .build(&tokens.kit)
            .key(self.key.clone())
            .invalid(self.invalid)
    }
}
