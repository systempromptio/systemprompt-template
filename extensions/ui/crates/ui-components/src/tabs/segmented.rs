//! A segmented control: two to five mutually exclusive options in one row,
//! exposed as a radio group. For navigation between panels use the tab list
//! in the parent module.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::El;
use systemprompt_ui_theme::rune_kit::{SegmentedControl, State};

use super::fit;

/// What a segmented control shows. The caller owns the selected index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentedProps {
    key: String,
    label: String,
    options: Vec<String>,
    selected: Option<usize>,
    shown: Vec<(usize, State)>,
    compact: bool,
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
        let mut control = SegmentedControl::new(&self.options, self.selected)
            .label(self.label.clone())
            .fit();
        for (index, shown) in &self.shown {
            control = control.segment_state(*index, *shown);
        }
        let kit = fit::kit(tokens, self.compact);
        let strip = control
            .on_pick(move |s: &mut S, index, _| on_select(s, index))
            .build(&kit)
            .key(self.key.clone());
        fit::inside_pane(strip)
    }
}
