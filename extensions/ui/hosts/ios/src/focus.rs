//! What the focused element asks of the shell: whether it takes text (so the
//! shell raises the keyboard), whether that text is secret, and where the
//! field and its caret are (so the shell can place the candidate bar and keep
//! the field clear of the keyboard).
//!
//! Rune's own query for a soft keyboard's needs (`focused_editable_input`) is
//! Android-only at the pin, so this reads the same facts from the public
//! accessibility tree: the focused node's role, read-only and disabled state.
//! Rune has no public input-mode query on iOS; a search field's role is the
//! one keyboard hint the tree carries. `Tracker` builds the tree only when the
//! focused key changes, not every frame.

use systemprompt_ui_components::theme::rune::Runtime;
use systemprompt_ui_components::theme::rune::accesskit::Role;

use crate::text::unit_at;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Focus {
    pub key: Option<String>,
    pub editable: bool,
    pub secure: bool,
    pub multiline: bool,
    pub search: bool,
}

const fn takes_text(role: Role) -> bool {
    matches!(
        role,
        Role::TextInput
            | Role::MultilineTextInput
            | Role::SearchInput
            | Role::PasswordInput
            | Role::EditableComboBox
            | Role::Terminal
    )
}

pub fn read<S: 'static>(rt: &Runtime<S>) -> Focus {
    if !rt.has_focus() {
        return Focus::default();
    }
    let presented = rt.presented_focus_key().map(str::to_owned);
    let tree = rt.accessibility_tree();
    let Some((_, node)) = tree.nodes.iter().find(|(id, _)| *id == tree.focus) else {
        return Focus {
            key: presented,
            ..Focus::default()
        };
    };
    let role = node.role();
    Focus {
        key: node.author_id().map(str::to_owned).or(presented),
        editable: takes_text(role) && !node.is_read_only() && !node.is_disabled(),
        secure: role == Role::PasswordInput || rt.has_secure_focus(),
        multiline: role == Role::MultilineTextInput,
        search: role == Role::SearchInput,
    }
}

/// Focus as of the last frame, with a generation the shell compares to learn
/// that it changed.
#[derive(Debug, Default)]
pub struct Tracker {
    seen: Option<(bool, Option<String>)>,
    current: Focus,
    generation: u32,
}

impl Tracker {
    /// Re-reads focus when the focused key moved; true when it changed.
    pub fn update<S: 'static>(&mut self, rt: &Runtime<S>) -> bool {
        let now = (rt.has_focus(), rt.presented_focus_key().map(str::to_owned));
        if self.seen.as_ref() == Some(&now) {
            return false;
        }
        self.seen = Some(now);
        let next = read(rt);
        if next == self.current {
            return false;
        }
        self.current = next;
        self.generation = self.generation.wrapping_add(1);
        true
    }

    pub const fn current(&self) -> &Focus {
        &self.current
    }

    pub const fn generation(&self) -> u32 {
        self.generation
    }
}

/// The focused field's text (none for a secure field), its selection in
/// UTF-16 units, its rectangle and its caret line, in view points.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub text: Option<String>,
    pub selection: [usize; 2],
    pub rect: [f32; 4],
    pub caret: Option<[f32; 4]>,
}

pub fn field<S: 'static>(rt: &Runtime<S>) -> Option<Field> {
    let info = rt
        .elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)?;
    let selection = match (&info.text, info.edit_range) {
        (Some(text), Some([anchor, focus])) => {
            let (a, b) = (unit_at(text, anchor), unit_at(text, focus));
            [a.min(b), a.max(b)]
        },
        _ => [0, 0],
    };
    Some(Field {
        text: info.text,
        selection,
        rect: info.rect,
        caret: info.caret,
    })
}
