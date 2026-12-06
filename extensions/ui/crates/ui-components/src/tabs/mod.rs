//! Tabs: one tab per panel on the shared strip, the selected one pointing at
//! the panel it shows.
//!
//! The same control in its radio-group form is [`segmented`], for a choice that
//! is not navigation.

mod fit;
pub mod segmented;
mod strip;
pub mod track;

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::El;
use systemprompt_ui_theme::rune_kit::State;

use strip::Strip;

/// What a tab list shows. The caller owns the selected index and sets it in
/// the select handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabsProps {
    key: String,
    label: String,
    tabs: Vec<String>,
    selected: usize,
    panel: Option<String>,
    shown: Vec<(usize, State)>,
    compact: bool,
    touch: bool,
    keys: Vec<String>,
}

impl TabsProps {
    pub fn new(key: impl Into<String>, label: impl Into<String>, tabs: Vec<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            tabs,
            selected: 0,
            panel: None,
            shown: Vec::new(),
            compact: false,
            touch: false,
            keys: Vec::new(),
        }
    }

    pub const fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    // Why: the key of the panel element the selected tab shows, so a reader
    // can move from the tab to its content.
    pub fn panel(mut self, key: impl Into<String>) -> Self {
        self.panel = Some(key.into());
        self
    }

    // Why: the shorter strip for a pane header or a drawer, beside 24pt tools.
    #[must_use]
    pub const fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    // Why: the caller's own key for each tab in order, in place of
    // `segment{i}`, so two strips on one page do not share keys.
    #[must_use]
    pub fn tab_keys(mut self, keys: Vec<String>) -> Self {
        self.keys = keys;
        self
    }

    // Why: on a touch screen each segment is a full touch target tall.
    #[must_use]
    pub const fn touch(mut self) -> Self {
        self.touch = true;
        self
    }

    pub fn disabled_tab(self, index: usize) -> Self {
        self.tab_shown(index, State::Disabled)
    }

    pub fn tab_shown(mut self, index: usize, shown: State) -> Self {
        self.shown.push((index, shown));
        self
    }

    pub fn view<S: 'static>(
        &self,
        tokens: &Tokens,
        on_select: impl Fn(&mut S, usize) + Clone + 'static,
    ) -> El {
        Strip {
            key: &self.key,
            label: &self.label,
            labels: &self.tabs,
            keys: &self.keys,
            selected: Some(self.selected),
            shown: &self.shown,
            tabs: true,
            controls: self.panel.as_deref(),
            compact: self.compact,
            touch: self.touch,
        }
        .build(tokens, on_select)
    }
}
