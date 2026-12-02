//! What a picker lists: one item per choice with its group, a line of
//! detail, the facts the detail column shows, and how recently it was used.

use crate::transcript::RowRef;

/// One line of an item's detail: what it is and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub name: String,
    pub value: String,
}

impl Fact {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

/// One choice.
///
/// `recent` is its place among the recently used (0 the latest), `current`
/// marks what is chosen now, `hint` is the second line its row shows, `tag` a
/// short mark beside the name, and `tags` the model modal's quiet marks after
/// it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PickerItem {
    pub id: RowRef,
    pub label: String,
    pub group: String,
    pub hint: Option<String>,
    pub tag: Option<String>,
    pub tags: Vec<String>,
    pub facts: Vec<Fact>,
    pub recent: Option<usize>,
    pub current: bool,
}

impl PickerItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            id: RowRef(id.into()),
            label: label.into(),
            group: group.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    #[must_use]
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    #[must_use]
    pub fn fact(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.facts.push(Fact::new(name, value));
        self
    }

    #[must_use]
    pub const fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    // Why: the item's place in `recent`, the ids most recently used first.
    #[must_use]
    pub fn recent_in(mut self, recent: &[String]) -> Self {
        self.recent = recent.iter().position(|id| *id == self.id.0);
        self
    }
}

/// Where a picker's list stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerList {
    Loading,
    Ready(Vec<PickerItem>),
    Failed { cause: String },
    Offline,
    Refused { cause: String },
}
