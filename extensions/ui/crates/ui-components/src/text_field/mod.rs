//! A single-line text field: the kit's own shell around rune-kit's plain
//! `TextInput`, under rune-kit's `Field` for the visible label, the hint and
//! the error that replaces it. The shell is what makes a field read as a
//! field on every ground (NF-49): a control fill, a hairline edge that
//! reaches the non-text contrast with a heavier bottom edge, and a ring just
//! inside the box in the focus colour while focus is within, in the danger
//! colour while invalid. Typing, selection and composition are Rune's own
//! field; the caller owns the `TextEdit` and lends it each frame.

mod area;

pub use area::{AreaDraft, TextAreaProps};

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{Color, El, Icon, TextEdit, row};

use crate::button::Glyph;
use crate::contrast::{self, ratio};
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
    labelled: bool,
    autofocus: bool,
    input_key: Option<String>,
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
            labelled: true,
            autofocus: false,
            input_key: None,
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

    // Why: a search, a rename or a filter field draws no label of its own:
    // its place names it. The label still names it to a reader.
    pub const fn labelless(mut self) -> Self {
        self.labelled = false;
        self
    }

    // Why: the field a dialog or a step opens on takes focus when it shows;
    // the flag goes on the input itself, which the shell around it is not.
    pub const fn autofocus(mut self) -> Self {
        self.autofocus = true;
        self
    }

    // Why: a field other code focuses by a key it already names (the
    // sidebar's search, which the palette and a chord focus) keeps that key
    // on the input; otherwise the input is `<key>-input`.
    pub fn input_key(mut self, key: impl Into<String>) -> Self {
        self.input_key = Some(key.into());
        self
    }

    pub fn view<S: 'static>(
        &self,
        tokens: &Tokens,
        edit: &TextEdit,
        on_edit: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> El {
        self.view_with(tokens, edit, on_edit, |input| input)
    }

    // Why: what one field needs beyond the props (a submit handler, an
    // input mode, a change handler, spans) is set on rune-kit's own input by
    // `more`, so the kit's shell stays the one way a field is drawn.
    pub fn view_with<S: 'static>(
        &self,
        tokens: &Tokens,
        edit: &TextEdit,
        on_edit: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
        more: impl FnOnce(TextInput) -> TextInput,
    ) -> El {
        let kit = &tokens.kit;
        let aside = self.error.as_ref().or(self.hint.as_ref());
        let invalid = self.error.is_some();
        let mut input = TextInput::new(edit)
            .label(self.label.clone())
            .placeholder(self.placeholder.clone())
            .width(None)
            .plain()
            .invalid(invalid)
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
        let input = more(input)
            .build(kit)
            .key(
                self.input_key
                    .clone()
                    .unwrap_or_else(|| format!("{}-input", self.key)),
            )
            .grow(1.0);
        let input = if self.autofocus {
            input.autofocus()
        } else {
            input
        };
        if !self.labelled {
            return shell(tokens, self.key.clone(), input, invalid, self.shown);
        }
        let control = shell(
            tokens,
            format!("{}-shell", self.key),
            input,
            invalid,
            self.shown,
        );
        let mut field = Field::new().label(self.label.clone()).control(control);
        if let Some(text) = aside {
            field = field.suffix(text.clone());
        }
        field.build(kit).key(self.key.clone())
    }
}

// Why: the box a field is. rune-kit's boxed input fills with the panel's
// own colour and its only edge at rest is a 6% shadow, so on a panel it
// reads as bare text; the plain input sits in this box instead.
fn shell(t: &Tokens, key: String, input: El, invalid: bool, shown: State) -> El {
    let l = &t.layout;
    let c = &t.kit.c;
    let line = if invalid { c.danger.fg } else { edge(t) };
    let ring = if invalid {
        c.danger.fg
    } else {
        crate::focus::color(t)
    };
    let width = crate::focus::width(t);
    let boxed = row()
        .key(key)
        .w_full()
        .center_y()
        .fill(fill(t))
        .hover_fill(c.layer_02)
        .radius(l.control_radius)
        .continuous_corners()
        .border_sides([l.edge, l.edge, l.hairline, l.edge], line)
        .focus_within_ring(width, -width, ring)
        .child(input);
    let boxed = crate::motion::pressable(t, boxed);
    // Why: a gallery story's forced focus draws the ring live focus draws.
    if shown == State::Focus {
        boxed.outline(width, -width, ring)
    } else {
        boxed
    }
}

/// The field's edge on a container that is one field with more than its
/// text (the composer: the draft with its toolbar): the edge colour with its
/// heavier bottom, and the focus ring inside the box while focus is within.
#[must_use]
pub fn field_edge(t: &Tokens, el: El) -> El {
    let l = &t.layout;
    let width = crate::focus::width(t);
    el.border_sides([l.edge, l.edge, l.hairline, l.edge], edge(t))
        .focus_within_ring(width, -width, crate::focus::color(t))
}

// Why: a field's fill is the control background, the role a control stands
// on, not the panel's.
#[must_use]
pub const fn fill(t: &Tokens) -> Color {
    t.kit.c.surface_base
}

// Why: what a field's edge is read against: the grounds a field sits on
// (the window, a panel, a raised card) and its own fill.
#[must_use]
pub const fn grounds(t: &Tokens) -> [Color; 4] {
    let c = &t.kit.c;
    [c.page, c.bg_base, c.layer_01, fill(t)]
}

// Why: the edge's colour: the first of the theme's strong border, control
// border and muted inks that reaches the non-text contrast on every ground,
// else the base text colour, which always does.
#[must_use]
pub fn edge(t: &Tokens) -> Color {
    let c = &t.kit.c;
    let weakest = |ink: Color| {
        grounds(t)
            .into_iter()
            .map(|g| ratio(ink, g))
            .fold(f32::INFINITY, f32::min)
    };
    [c.border_strong, c.std_border, c.icon_muted, c.text_muted]
        .into_iter()
        .find(|ink| weakest(*ink) >= contrast::NON_TEXT)
        .unwrap_or(c.text_base)
}
