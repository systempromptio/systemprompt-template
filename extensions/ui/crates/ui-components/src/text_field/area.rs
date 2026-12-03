//! The multi-line text field: rune-kit's plain `TextArea` in the same shell
//! as the single-line field, so a draft reads as a field on every ground
//! (NF-49): the control fill, the quiet resting hairline with its heavier
//! bottom edge, the focus colour on that edge while it holds focus, and the
//! keyboard's focus ring just inside the box. It draws no visible label (its
//! place names it); the label still names it to a reader. The caller owns the
//! `TextEdit` and lends it each frame.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, TextEdit};
use systemprompt_ui_theme::rune_kit::{Kit, State, TextArea};

use super::{Look, shell};

/// The text a multi-line field edits and where the caller's state keeps it.
#[derive(Debug)]
pub struct AreaDraft<'e, F> {
    text: &'e TextEdit,
    lens: F,
}

impl<'e, F> AreaDraft<'e, F> {
    // Why: the bound is stated here so a closure passed as `lens` is read
    // as one over every borrow of the state.
    pub const fn new<S>(text: &'e TextEdit, lens: F) -> Self
    where
        F: for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    {
        Self { text, lens }
    }
}

/// What a multi-line field shows besides its text, and how far it grows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextAreaProps {
    key: String,
    label: String,
    placeholder: String,
    min_rows: usize,
    max_rows: usize,
    bare: bool,
    invalid: bool,
}

impl TextAreaProps {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            placeholder: String::new(),
            min_rows: 1,
            max_rows: 1,
            bare: false,
            invalid: false,
        }
    }

    // Why: a field whose value was refused draws the shell's invalid edge,
    // as the single-line field does.
    #[must_use]
    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    // Why: the area inside a container that draws the field's edge itself
    // (`field_edge`), so the draft and its toolbar read as one field.
    pub const fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    // Why: the field starts at `min` lines and grows with its text to
    // `max`, then scrolls.
    pub const fn grow(mut self, min: usize, max: usize) -> Self {
        self.min_rows = min;
        self.max_rows = max;
        self
    }

    // Why: the area itself carries the props' key, so focus asked for by
    // that key lands on the text; the shell around it is `<key>-shell`.
    // `kit` is the caller's, which may set the area's own metrics (a
    // phone's taller leading). The area is rune-kit's own, over the
    // caller's text (`draft`); `more` sets what one area needs beyond the
    // props (key and change handlers) on rune-kit's own area.
    pub fn view_with<S: 'static, F>(
        &self,
        tokens: &Tokens,
        kit: &Kit,
        draft: AreaDraft<'_, F>,
        more: impl FnOnce(TextArea) -> TextArea,
    ) -> El
    where
        F: for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    {
        let focused = draft.text.focused;
        let area = TextArea::new(draft.text)
            .label(self.label.clone())
            .placeholder(self.placeholder.clone())
            .plain()
            .width(None)
            .auto_grow(self.min_rows, self.max_rows)
            .on_edit(draft.lens);
        let area = more(area)
            .build(kit)
            .key(self.key.clone())
            .grow(1.0)
            .shrink()
            .min_w(tokens.layout.space.none);
        if self.bare {
            return area;
        }
        shell(
            tokens,
            format!("{}-shell", self.key),
            area,
            Look {
                invalid: self.invalid,
                disabled: false,
                shown: State::Rest,
                focused,
                soft: false,
            },
        )
    }
}
