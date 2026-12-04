//! The row editor drawn: one row of fields per entry with its remove
//! button, the add button under them, the empty line when there is none,
//! the reason the add button is off at the maximum, and an error on each
//! row whose name another row holds. A variable's name is written in
//! capitals as it is typed. At Compact a row's fields stack.

use super::strings::RowWords;
use super::variable_name;
use crate::button::{ButtonKind, ButtonProps, fit};
use crate::empty_state::EmptyState;
use crate::icon_button::{IconButtonKind, IconButtonProps};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::text_field::TextFieldProps;
use crate::theme::Tokens;
use crate::theme::rune::{El, TextEdit, col, row};
use crate::typography::caption;

/// What the rows hold: a list item, a server (name and address) or a
/// variable (name and value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EditorRowKind {
    #[default]
    List,
    Servers,
    Variables,
}

/// Lends a row's field to the text input: the row's index, its name or
/// value edit.
pub type FieldAccess<S> = fn(&mut S, usize) -> &mut TextEdit;

/// The caller's handlers: the two fields of a row, add and remove.
pub struct RowEvents<S> {
    pub name: FieldAccess<S>,
    pub value: Option<FieldAccess<S>>,
    pub add: fn(&mut S),
    pub remove: fn(&mut S, usize),
}

/// One row as drawn: its fields' edits and whether its name is repeated.
pub struct EditorRow<'a> {
    pub name: &'a TextEdit,
    pub value: Option<&'a TextEdit>,
    pub repeated: bool,
}

/// A list-of-rows editor over the caller's rows.
pub struct RowEditor<'a, S> {
    key: String,
    label: String,
    kind: EditorRowKind,
    locale: Locale,
    rows: Vec<EditorRow<'a>>,
    max: Option<usize>,
    disabled: bool,
    busy: bool,
    class: SizeClass,
    events: RowEvents<S>,
}

impl<'a, S: 'static> RowEditor<'a, S> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        kind: EditorRowKind,
        events: RowEvents<S>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind,
            locale: Locale::En,
            rows: Vec::new(),
            max: None,
            disabled: false,
            busy: false,
            class: SizeClass::Regular,
            events,
        }
    }

    #[must_use]
    pub fn rows(mut self, rows: Vec<EditorRow<'a>>) -> Self {
        self.rows = rows;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    // Why: while the rows are being saved nothing in them can change.
    #[must_use]
    pub const fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    fn say(&self, word: RowWords, number: usize) -> String {
        word.say(self.locale, &[("number", &number.to_string())])
    }

    fn labels(&self, number: usize) -> (String, Option<String>) {
        match self.kind {
            EditorRowKind::List => (self.say(RowWords::Item, number), None),
            EditorRowKind::Servers => (
                self.say(RowWords::ServerName, number),
                Some(self.say(RowWords::ServerUrl, number)),
            ),
            EditorRowKind::Variables => (
                self.say(RowWords::VariableName, number),
                Some(self.say(RowWords::VariableValue, number)),
            ),
        }
    }

    fn row(&self, t: &Tokens, index: usize, entry: &EditorRow<'_>) -> El {
        let still = self.disabled || self.busy;
        let (name_label, value_label) = self.labels(index + 1);
        let error = entry
            .repeated
            .then(|| RowWords::Repeated.text(self.locale).to_owned());
        let name = self.events.name;
        let base = format!("{}-row-{index}", self.key);
        let props = TextFieldProps::new(format!("{base}-name"), name_label)
            .labelless()
            .error(error)
            .disabled(still);
        let capitals = self.kind == EditorRowKind::Variables;
        let name_field = props.view_with(
            t,
            entry.name,
            move |s: &mut S| name(s, index),
            move |input| {
                if capitals {
                    input.on_change(move |s: &mut S, _| capitalise(name(s, index)))
                } else {
                    input
                }
            },
        );
        let mut fields = if self.class.is_compact() {
            col().w_full().gap(t.layout.space.xs)
        } else {
            row().grow(1.0).gap(t.layout.space.xs)
        }
        .child(name_field.grow(1.0));
        if let (Some(edit), Some(value), Some(label)) =
            (entry.value, self.events.value, value_label)
        {
            let field = TextFieldProps::new(format!("{base}-value"), label)
                .labelless()
                .disabled(still)
                .view(t, edit, move |s: &mut S| value(s, index));
            fields = fields.child(field.grow(1.0));
        }
        let remove = self.events.remove;
        let button = IconButtonProps::new(
            format!("{base}-remove"),
            t.kit.glyph.close,
            self.say(RowWords::Remove, index + 1),
        )
        .kind(IconButtonKind::Ghost)
        .disabled(still)
        .view(t, move |s: &mut S| remove(s, index));
        row()
            .key(base)
            .role("listitem")
            .w_full()
            .gap(t.layout.space.xs)
            .child(fields.grow(1.0))
            .child(button)
    }

    pub fn build(self, t: &Tokens) -> El {
        let space = &t.layout.space;
        let mut list = col()
            .key(format!("{}-rows", self.key))
            .role("list")
            .label(self.label.clone())
            .w_full()
            .gap(space.xs);
        for (index, entry) in self.rows.iter().enumerate() {
            list = list.child(self.row(t, index, entry));
        }
        let mut editor = col()
            .key(self.key.clone())
            .role("group")
            .label(self.label.clone())
            .w_full()
            .gap(space.sm)
            .busy(self.busy);
        if self.rows.is_empty() {
            let empty = match self.kind {
                EditorRowKind::List => RowWords::EmptyList,
                EditorRowKind::Servers => RowWords::EmptyServers,
                EditorRowKind::Variables => RowWords::EmptyVariables,
            };
            editor = editor.child(
                EmptyState::new(format!("{}-empty", self.key), empty.text(self.locale)).build(t),
            );
        } else {
            editor = editor.child(list);
        }
        let full = self.max.is_some_and(|max| self.rows.len() >= max);
        let add_word = match self.kind {
            EditorRowKind::List => RowWords::Add,
            EditorRowKind::Servers => RowWords::AddServer,
            EditorRowKind::Variables => RowWords::AddVariable,
        };
        let add = self.events.add;
        let button = ButtonProps::new(format!("{}-add", self.key), add_word.text(self.locale))
            .kind(ButtonKind::Secondary)
            .disabled(full || self.disabled || self.busy)
            .view(t, move |s: &mut S| add(s))
            .min_h(self.class.rows(t).hit);
        editor = editor.child(fit(self.class, button));
        if let (true, Some(max)) = (full, self.max) {
            let reason = RowWords::Full.say(self.locale, &[("max", &max.to_string())]);
            editor = editor.child(caption(t, self.class, reason).key(format!("{}-full", self.key)));
        }
        editor
    }
}

// Why: the caret stays where it was; a letter whose capital is longer
// moves it to the end, the one place still on a character boundary.
fn capitalise(edit: &mut TextEdit) {
    let upper = variable_name(&edit.text);
    if upper == edit.text {
        return;
    }
    let same = upper.len() == edit.text.len();
    let (anchor, focus) = (edit.anchor, edit.focus);
    edit.text = upper;
    if same {
        edit.set_selection(anchor, focus);
    } else {
        edit.set_caret(edit.text.len());
    }
}

impl<S> std::fmt::Debug for RowEvents<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RowEvents").finish_non_exhaustive()
    }
}

impl std::fmt::Debug for EditorRow<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EditorRow")
            .field("repeated", &self.repeated)
            .finish_non_exhaustive()
    }
}

impl<S> std::fmt::Debug for RowEditor<'_, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RowEditor")
            .field("key", &self.key)
            .field("label", &self.label)
            .field("rows", &self.rows)
            .finish_non_exhaustive()
    }
}
