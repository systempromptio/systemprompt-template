//! A segmented control: two to five mutually exclusive options in one row,
//! exposed as a radio group. For navigation between panels use the tab list
//! in the parent module.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::El;
use systemprompt_ui_theme::rune_kit::State;

use super::strip::Strip;

/// What a segmented control shows. The caller owns the selected index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentedProps {
    key: String,
    label: String,
    options: Vec<String>,
    selected: Option<usize>,
    shown: Vec<(usize, State)>,
    compact: bool,
    touch: bool,
}

impl SegmentedProps {
    pub fn new(key: impl Into<String>, label: impl Into<String>, options: Vec<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            options,
            selected: None,
            shown: Vec::new(),
            compact: false,
            touch: false,
        }
    }

    pub const fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    // Why: the shorter control for a pane header, beside 24pt tools.
    #[must_use]
    pub const fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    // Why: on a touch screen each segment is a full touch target tall.
    #[must_use]
    pub const fn touch(mut self) -> Self {
        self.touch = true;
        self
    }

    pub fn disabled_option(self, index: usize) -> Self {
        self.option_shown(index, State::Disabled)
    }

    pub fn option_shown(mut self, index: usize, shown: State) -> Self {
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
            labels: &self.options,
            keys: &[],
            selected: self.selected,
            shown: &self.shown,
            tabs: false,
            controls: None,
            compact: self.compact,
            touch: self.touch,
        }
        .build(tokens, on_select)
    }
}
