//! What the host holds for the pickers: which one is open, its query, its
//! active row, how far its Compact sheet is raised, and the element that
//! opened it, which takes focus back when it closes and anchors it while
//! open.

use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::PickerKind;

/// The open picker, if any, and where it stands.
///
/// `locale` is the language the pickers speak; the default is English.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PickerState {
    pub locale: Locale,
    kind: Option<PickerKind>,
    search: TextEdit,
    active: usize,
    opener: Option<String>,
    sheet: DrawerState,
}

impl PickerState {
    // Why: opens `kind` with an empty query and its field focused, keeping
    // the key of the element that opened it; opening another replaces it.
    pub fn open(&mut self, kind: PickerKind, opener: impl Into<String>) {
        self.kind = Some(kind);
        self.search.clear();
        self.search.focused = true;
        self.active = 0;
        self.opener = Some(opener.into());
        self.sheet.open();
    }

    // Why: closes the picker and hands back the opener's key, for focus.
    pub const fn close(&mut self) -> Option<String> {
        self.kind = None;
        self.search.focused = false;
        self.sheet.close();
        self.opener.take()
    }

    // Why: a picker opened by typing ("@" or "/" in the composer) starts
    // with what was typed after the trigger.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.search = TextEdit::new(query.into());
        self.search.focused = self.kind.is_some();
        self.active = 0;
    }

    #[must_use]
    pub const fn kind(&self) -> Option<PickerKind> {
        self.kind
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.kind.is_some()
    }

    #[must_use]
    pub fn query(&self) -> &str {
        &self.search.text
    }

    #[must_use]
    pub const fn active(&self) -> usize {
        self.active
    }

    #[must_use]
    pub fn opener(&self) -> Option<&str> {
        self.opener.as_deref()
    }

    pub(crate) const fn search(&self) -> &TextEdit {
        &self.search
    }

    pub(crate) const fn search_mut(&mut self) -> &mut TextEdit {
        &mut self.search
    }

    pub(crate) const fn sheet(&self) -> &DrawerState {
        &self.sheet
    }

    pub(crate) const fn sheet_mut(&mut self) -> &mut DrawerState {
        &mut self.sheet
    }

    pub(crate) const fn set_active(&mut self, at: usize) {
        self.active = at;
    }

    // Why: moves the active row by `delta` among `count` rows, wrapping, as
    // the command palette does.
    pub const fn step(&mut self, count: usize, delta: isize) {
        if count == 0 {
            self.active = 0;
            return;
        }
        let n = count.cast_signed();
        self.active = (self.active.cast_signed() + delta)
            .rem_euclid(n)
            .cast_unsigned();
    }
}
