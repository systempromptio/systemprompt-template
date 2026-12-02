//! A single-line text field: the kit's own shell around rune-kit's plain
//! `TextInput`, under rune-kit's `Field` for the visible label, the hint and
//! the error that replaces it. The shell is what makes a field read as a
//! field on every ground (NF-49): the subtle control fill (translucent over
//! the window's material) and, at rest, a hairline in the subtle stroke with
//! a heavier bottom edge, as a Fluent text box has. While the field holds
//! focus its bottom edge is the focus colour, which carries the non-text
//! contrast (the danger colour while invalid); the focus ring around the box
//! is drawn for keyboard focus alone. Typing, selection and composition are
//! Rune's own field; the caller owns the `TextEdit` and lends it each frame.

mod area;

pub use area::{AreaDraft, TextAreaProps};

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{Color, El, Icon, TextEdit, col, el, row};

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
        let look = Look {
            invalid,
            shown: self.shown,
            focused: edit.focused,
        };
        if !self.labelled {
            return shell(tokens, self.key.clone(), input, look);
        }
        let control = shell(tokens, format!("{}-shell", self.key), input, look);
        let mut field = Field::new().label(self.label.clone()).control(control);
        if let Some(text) = aside {
            field = field.suffix(text.clone());
        }
        field.build(kit).key(self.key.clone())
    }
}

/// What a field's box shows besides its input: invalid, the forced state a
/// gallery story asks for, and whether the field holds focus now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Look {
    invalid: bool,
    shown: State,
    focused: bool,
}

// Why: the box a field is. rune-kit's boxed input fills with the panel's
// own colour and its only edge at rest is a 6% shadow, so on a panel it
// reads as bare text; the plain input sits in this box instead. Focus,
// from the pointer or the keyboard, turns the bottom edge into the focus
// colour (Fluent's text box); the ring is the keyboard's alone (N2).
fn shell(t: &Tokens, key: String, input: El, look: Look) -> El {
    let l = &t.layout;
    let c = &t.kit.c;
    let line = if look.invalid { c.danger.fg } else { edge(t) };
    let width = crate::focus::width(t);
    let marked = look.invalid || look.focused || look.shown == State::Focus;
    let bottom = if marked { l.space.none } else { l.hairline };
    let boxed = col()
        .key(key)
        .w_full()
        .fill(fill(t))
        .hover_fill(c.layer_02)
        .radius(l.control_radius)
        .continuous_corners()
        .clip_rounded(l.control_radius)
        .border_sides([l.edge, l.edge, bottom, l.edge], line)
        .focus_visible_within_ring(width, -width, crate::focus::color(t))
        .child(row().key("field-row").w_full().center_y().child(input));
    let boxed = if marked {
        let ink = if look.invalid {
            c.danger.fg
        } else {
            indicator(t)
        };
        boxed.child(el().key("focus-edge").w_full().h(width).fill(ink))
    } else {
        boxed
    };
    crate::motion::pressable(t, boxed)
}

/// The field's edge on a container that is one field with more than its
/// text (the composer: the draft with its toolbar): the subtle hairline
/// with its heavier bottom, and the focus ring inside the box only while the
/// keyboard put focus within; a click draws no ring around it.
#[must_use]
pub fn field_edge(t: &Tokens, el: El) -> El {
    let l = &t.layout;
    let width = crate::focus::width(t);
    el.border_sides([l.edge, l.edge, l.hairline, l.edge], edge(t))
        .focus_visible_within_ring(width, -width, crate::focus::color(t))
}

// Why: a field's fill is the control background, the role a control stands
// on, not the panel's; over a live material it is the subtle control fill a
// secondary button takes, so the field is a translucent control on the
// glass, not a white box, and its hairline names it.
#[must_use]
pub fn fill(t: &Tokens) -> Color {
    if crate::environment::get().material {
        crate::button::control_fill(t)
    } else {
        t.kit.c.surface_base
    }
}

// Why: the focused field's bottom edge, the focus colour, which reaches the
// non-text contrast on every ground a field sits on.
#[must_use]
pub fn indicator(t: &Tokens) -> Color {
    crate::focus::color(t)
}

// Why: what a field's edge is read against: the grounds a field sits on
// (the window, a panel, a raised card) and its own fill.
#[must_use]
pub fn grounds(t: &Tokens) -> [Color; 4] {
    let c = &t.kit.c;
    [c.page, c.bg_base, c.layer_01, fill(t)]
}

// Why: the resting edge is the subtle stroke, a quiet hairline (NF-48);
// the 3:1 edge is the focus indicator's alone, so a field at rest never
// reads as a heavy outlined box on the material.
#[must_use]
pub const fn edge(t: &Tokens) -> Color {
    t.kit.c.border_muted
}
