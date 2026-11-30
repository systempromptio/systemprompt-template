//! A single-line text field: rune-kit's `Field` around its `TextInput`, with a
//! visible label, a hint under the input and an error that replaces the hint
//! and marks the input invalid. Typing, selection and composition are Rune's
//! own field; the caller owns the `TextEdit` and lends it each frame.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, Icon, TextEdit};

use crate::button::Glyph;
use systemprompt_ui_theme::rune_kit::{Field, State, TextInput};

/// What a text field shows besides its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextFieldProps {
    key: String,
    label: String,
    hint: Option<String>,
    error: Option<String>,
    placeholder: String,
    disabled: bool,
    leading: Option<Glyph>,
    shown: State,
}

impl TextFieldProps {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            hint: None,
            error: None,
            placeholder: String::new(),
            disabled: false,
            leading: None,
            shown: State::Rest,
        }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    // Why: an error is the invalid state; the field has no invalid flag apart
    // from a message, so a reader always hears why.
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    // Why: a glyph inside the field before the text, in the muted icon ink:
    // a search field's magnifier.
    pub const fn leading_icon(mut self, glyph: &'static Icon) -> Self {
        self.leading = Some(Glyph::new(glyph));
        self
    }

    pub const fn shown(mut self, shown: State) -> Self {
        self.shown = shown;
        self
    }

    pub fn view<S: 'static>(
        &self,
        tokens: &Tokens,
        edit: &TextEdit,
        on_edit: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> El {
        let kit = &tokens.kit;
        let aside = self.error.as_ref().or(self.hint.as_ref());
        let mut input = TextInput::new(edit)
            .label(self.label.clone())
            .placeholder(self.placeholder.clone())
            .width(None)
            .invalid(self.error.is_some())
            .state(self.shown)
            .disabled(self.disabled)
            .on_edit(on_edit);
        if let Some(text) = aside {
            input = input.description(text.clone());
        }
        if let Some(glyph) = self.leading {
            input = input
                .leading_icon(glyph.icon())
                .leading_icon_size(tokens.icons.sm);
        }
        let mut field = Field::new()
            .label(self.label.clone())
            .control(input.build(kit).key(format!("{}-input", self.key)));
        if let Some(text) = aside {
            field = field.suffix(text.clone());
        }
        field.build(kit).key(self.key.clone())
    }
}
