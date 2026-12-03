//! A labelled group of radio buttons: one choice of a few, all visible.
//!
//! Arrow keys move the choice inside the group and Tab leaves it, as Rune's
//! focus group has it. The control is drawn here rather than by rune-kit's
//! `RadioGroup`, whose unchecked ring is its strong border, a heavy ring in
//! both schemes; here the ring is the control edge, hover steps it, and a
//! checked control is the accent fill with a dot in the ink that reads on it.

mod item;

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, col, text};
use systemprompt_ui_theme::rune_kit::State;

use crate::size_class::SizeClass;
use crate::typography::TextRole;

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
    shown: Vec<(usize, State)>,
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
            shown: Vec::new(),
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

    // Why: a gallery story forces hover, press or focus on one option; live
    // input drives them otherwise.
    pub fn option_shown(mut self, index: usize, shown: State) -> Self {
        self.shown.push((index, shown));
        self
    }

    pub fn view<S: 'static>(
        &self,
        tokens: &Tokens,
        on_select: impl Fn(&mut S, usize) + Clone + 'static,
    ) -> El {
        let s = &tokens.layout.space;
        let quiet = TextRole::Meta;
        let mut root = col()
            .key(self.key.clone())
            .role("radiogroup")
            .label(self.label.clone())
            .focus_group()
            .gap(s.xs)
            .child(
                text(self.label.clone())
                    .key("label")
                    .font(TextRole::BodyStrong.style(tokens, SizeClass::Regular))
                    .color(tokens.kit.c.text_base)
                    .a11y_hidden(),
            );
        if let Some(d) = &self.description {
            let ink = if self.invalid {
                tokens.kit.c.danger.fg
            } else {
                quiet.ink(tokens)
            };
            root = root.description(d.clone()).child(
                text(d.clone())
                    .key("description")
                    .font(quiet.style(tokens, SizeClass::Regular))
                    .color(ink)
                    .wrap()
                    .a11y_hidden(),
            );
        }
        let n = self.options.len();
        let mut items = col().key("items").gap(s.sm);
        for (i, option) in self.options.iter().enumerate() {
            let pick = on_select.clone();
            let shown = self
                .shown
                .iter()
                .rev()
                .find(|(at, _)| *at == i)
                .map_or(State::Rest, |(_, state)| *state);
            let look = item::Look {
                checked: self.selected == Some(i),
                disabled: self.disabled || option.disabled,
                invalid: self.invalid,
                shown,
            };
            let row = item::build(
                tokens,
                (&option.label, option.description.as_deref()),
                look,
                move |st: &mut S| pick(st, i),
            );
            items = items.child(row.key(format!("item{i}")).position_in_set(i + 1, n));
        }
        root.child(items)
            .disabled(self.disabled)
            .invalid(self.invalid)
    }
}
