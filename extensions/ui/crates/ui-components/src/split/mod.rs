//! A split layout on rune-kit's `SplitView`: the main pane with an optional
//! resizable, collapsible sidebar and inspector. rune-kit keeps each pane's
//! width and openness in a `PaneState` the caller stores, and opens and
//! closes the panes on the theme's disclosure token (the kit's motion is set
//! from it), so this wrapper only names the parts.

pub use crate::theme::rune_kit::PaneState;

use crate::theme::Tokens;
use crate::theme::rune::El;
use crate::theme::rune_kit::SplitView;

/// A main pane and the panes beside it.
pub struct SplitPane {
    key: String,
    view: SplitView,
}

impl SplitPane {
    pub fn new(key: impl Into<String>, main: El) -> Self {
        Self {
            key: key.into(),
            view: SplitView::new(main),
        }
    }

    // Why: rune-kit reads the pane's width and openness from the state the
    // caller keeps and writes a drag or a toggle back through `access`.
    #[must_use]
    pub fn sidebar<S: 'static>(
        mut self,
        state: &PaneState,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut PaneState + 'static,
        content: El,
    ) -> Self {
        self.view = self.view.sidebar(state, access, content);
        self
    }

    #[must_use]
    pub fn inspector<S: 'static>(
        mut self,
        state: &PaneState,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut PaneState + 'static,
        content: El,
    ) -> Self {
        self.view = self.view.inspector(state, access, content);
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        self.view.build(&t.kit).key(self.key)
    }
}
