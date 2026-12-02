//! The multiselect drawn: a labelled group of switches, one a choice, each
//! on while its choice counts as picked. Under an "all" default a note says
//! that every choice, including one added later, is picked; unpicking one
//! leaves "all" and picking the last back returns to it. A field with no
//! choices says so, an invalid one says why under the switches.

use std::rc::Rc;

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, col, text};

use super::strings::MultiWords;
use super::{MultiPick, Pick};
use crate::button::ButtonSize;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::switch::SwitchProps;
use crate::typography::TextRole;

/// One choice: the value it stores and the words it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiChoice {
    pub value: String,
    pub label: String,
}

/// A multiselect field.
#[derive(Debug, Clone)]
pub struct MultiSelect {
    key: String,
    label: String,
    choices: Vec<MultiChoice>,
    all_default: bool,
    locale: Locale,
    class: SizeClass,
    hint: Option<String>,
    error: Option<String>,
    disabled: bool,
}

impl MultiSelect {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        choices: Vec<MultiChoice>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            choices,
            all_default: false,
            locale: Locale::En,
            class: SizeClass::Regular,
            hint: None,
            error: None,
            disabled: false,
        }
    }

    #[must_use]
    pub const fn all_default(mut self, all: bool) -> Self {
        self.all_default = all;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn model(&self) -> MultiPick {
        MultiPick::new(
            self.choices.iter().map(|c| c.value.clone()).collect(),
            self.all_default,
        )
    }

    pub fn view<S: 'static>(
        &self,
        t: &Tokens,
        value: &Pick,
        on_change: impl Fn(&mut S, Pick) + 'static,
    ) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let caption = TextRole::Caption.style(t, self.class);
        let note = |key: &str, words: String, ink| {
            text(words)
                .key(format!("{}-{key}", self.key))
                .font(caption)
                .color(ink)
                .wrap()
                .w_full()
        };
        let mut group = col()
            .key(self.key.clone())
            .role("group")
            .label(self.label.clone())
            .w_full()
            .gap(s.xs)
            .child(
                text(self.label.clone())
                    .font(TextRole::BodyStrong.style(t, self.class))
                    .color(k.c.text_base)
                    .a11y_hidden(),
            );
        if let Some(hint) = &self.hint {
            group = group.child(note("hint", hint.clone(), k.c.text_muted));
        }
        if self.choices.is_empty() {
            return group.child(note(
                "empty",
                MultiWords::Empty.text(self.locale).to_owned(),
                k.c.text_muted,
            ));
        }
        if self.all_default && *value == Pick::All {
            group = group.child(note(
                "all",
                MultiWords::AllNote.text(self.locale).to_owned(),
                k.c.text_muted,
            ));
        }
        let model = Rc::new(self.model());
        let on_change = Rc::new(on_change);
        let size = if self.class.is_compact() {
            ButtonSize::Large
        } else {
            ButtonSize::Medium
        };
        for choice in &self.choices {
            let (model, on_change, value_now) =
                (Rc::clone(&model), Rc::clone(&on_change), value.clone());
            let value = choice.value.clone();
            let switch = SwitchProps::new(
                format!("{}-{}", self.key, choice.value),
                choice.label.clone(),
                model.is_picked(&value_now, &value),
            )
            .size(size)
            .disabled(self.disabled)
            .view(t, move |st: &mut S| {
                on_change(st, model.toggled(&value_now, &value));
            });
            group = group.child(switch);
        }
        if let Some(error) = &self.error {
            group = group.child(note("error", error.clone(), k.c.danger.fg).role("alert"));
        }
        group
    }
}
