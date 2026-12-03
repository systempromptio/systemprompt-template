//! One intent a command palette lists: its id, label, group, binding and
//! why it cannot run here, when it cannot.

/// One intent the palette lists.
///
/// `keybind` is the binding's display text (`Ctrl+K`) when it has one; `group`
/// heads the row's section and is searched too. `unavailable` is why the entry
/// cannot run here: the row is listed muted with that reason and takes no
/// choice (N11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteEntry {
    pub id: String,
    pub label: String,
    pub keybind: Option<String>,
    pub group: String,
    pub unavailable: Option<String>,
}

impl PaletteEntry {
    pub fn new(id: impl Into<String>, label: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            keybind: None,
            group: group.into(),
            unavailable: None,
        }
    }

    #[must_use]
    pub fn keybind(mut self, keybind: impl Into<String>) -> Self {
        self.keybind = Some(keybind.into());
        self
    }

    #[must_use]
    pub fn unavailable(mut self, reason: impl Into<String>) -> Self {
        self.unavailable = Some(reason.into());
        self
    }
}
