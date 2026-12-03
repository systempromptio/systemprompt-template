//! A single-line text field: the kit's own shell around rune-kit's plain
//! `TextInput`, under rune-kit's `Field` for the visible label, the hint and
//! the error that replaces it.
//!
//! The shell is what makes a field read as a field on every ground (NF-49): the
//! opaque control background on every ground (chrome over the material too)
//! and, at rest, one even edge on all four sides, the quietest stroke that
//! reaches the non-text contrast. While the field holds focus that edge is the
//! focus colour all round and a ring of the focus width lies just outside it
//! (the danger colour while invalid); the keyboard's own ring is drawn for
//! keyboard focus alone. Typing, selection and composition are Rune's own
//! field; the caller owns the `TextEdit` and lends it each frame.

mod area;

pub use area::{AreaDraft, TextAreaProps};

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{Color, El, Icon, TextEdit, col, row};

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
    soft: bool,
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
            soft: false,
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

    // Why: a search field on a Compact page rests like the composer, raised
    // on a hairline, its magnifier naming it; in use it takes the focus edge.
    pub const fn soft(mut self) -> Self {
        self.soft = true;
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
            disabled: self.disabled,
            shown: self.shown,
            focused: edit.focused,
            soft: self.soft,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Look {
    invalid: bool,
    disabled: bool,
    shown: State,
    focused: bool,
    soft: bool,
}

// Why: the box a field is. rune-kit's boxed input fills with the panel's
// own colour and its only edge at rest is a 6% shadow, so on a panel it
// reads as bare text; the plain input sits in this box instead. Its one
// even edge climbs the state ladder: the resting edge, the strong edge on
// hover, the focus colour with the focus ring outside it while it holds
// focus (pointer or keyboard), the danger colour while invalid and the
// disabled roles while disabled. No side is ever heavier than another.
fn shell(t: &Tokens, key: String, input: El, look: Look) -> El {
    let l = &t.layout;
    let c = &t.kit.c;
    let focused = look.focused || look.shown == State::Focus;
    let hovered = look.shown == State::Hover;
    let line = match look {
        Look { disabled: true, .. } => c.border_disabled,
        Look { invalid: true, .. } => c.danger.fg,
        _ if focused => indicator(t),
        _ if hovered => c.border_strong,
        _ => edge(t),
    };
    let ground = if look.disabled {
        c.surface_disabled
    } else if hovered {
        hover_fill(t)
    } else {
        fill(t)
    };
    let width = crate::focus::width(t);
    let marked = !look.disabled && (look.invalid || focused);
    let resting = look.soft && !marked && !look.disabled && !hovered;
    let (stroke, line, ground) = if resting {
        (l.hairline, t.phone.hairline, t.phone.raised)
    } else {
        (l.edge, line, ground)
    };
    let boxed = col().key(key).w_full().fill(ground);
    let boxed = if look.disabled || marked {
        boxed
    } else {
        boxed
            .hover_fill(hover_fill(t))
            .hover_border(c.border_strong)
    };
    let boxed = boxed
        .radius(l.control_radius)
        .continuous_corners()
        .clip_rounded(l.control_radius)
        .border(stroke, line)
        .child(row().key("field-row").w_full().center_y().child(input));
    // Why: the ring follows any focus inside the box, the pointer's too, so
    // a clicked field shows where typing goes; never at rest.
    let boxed = match look {
        Look { disabled: true, .. } => boxed,
        Look { invalid: true, .. } => boxed.focus_within_ring(width, -width, c.danger.fg),
        _ => boxed.focus_within_ring(width, -width, indicator(t)),
    };
    crate::motion::pressable(t, boxed)
}

#[must_use]
pub fn field_edge(t: &Tokens, el: El) -> El {
    let l = &t.layout;
    let width = crate::focus::width(t);
    el.border(l.edge, edge(t))
        .focus_visible_within_ring(width, -width, crate::focus::color(t))
}

// Why: a field's fill is the control background, opaque on every ground, so
// a field on the sidebar over Mica reads in both schemes.
#[must_use]
pub const fn fill(t: &Tokens) -> Color {
    t.kit.c.surface_base
}

// Why: the hovered field's fill, one visible step over its resting fill.
fn hover_fill(t: &Tokens) -> Color {
    t.kit.on(t.kit.c.hover, fill(t))
}

// Why: the focused field's edge and ring, the focus colour, which reaches the
// non-text contrast on every ground a field sits on.
#[must_use]
pub const fn indicator(t: &Tokens) -> Color {
    crate::focus::color(t)
}

// Why: the resting edge is the quietest stroke that reaches the non-text
// contrast against the field's fill, so a field's bounds are found without
// focus (WCAG 1.4.11).
#[must_use]
pub fn edge(t: &Tokens) -> Color {
    let c = &t.kit.c;
    crate::contrast::first_reaching(
        &[c.border_muted, c.border_base, c.border_strong],
        fill(t),
        crate::contrast::NON_TEXT,
    )
}
