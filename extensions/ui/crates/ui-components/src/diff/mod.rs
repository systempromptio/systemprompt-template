//! A diff view on rune-kit's: unified or split, a header per file with its
//! status and line counts, unchanged regions folded with controls to expand
//! them, and added, removed and context lines in ui-theme's diff colours.
//! rune-kit keeps the expansion, selection and scroll in a [`DiffState`] the
//! caller stores, which is why this component takes accessors to it.

mod input;

pub use input::{DiffContents, DiffFile, DiffHunk, DiffLine, DiffLineKind, DiffStatus, kit_files};

use crate::code::syntax_theme;
use crate::theme::Tokens;
use crate::theme::rune::El;
use crate::theme::rune_kit::Kit;
use crate::theme::rune_kit::diff::{DiffMode, DiffState, DiffView as KitDiffView};

pub use crate::theme::rune_kit::diff::DiffState as State;

/// Lines in one column, or old and new side by side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiffLayout {
    #[default]
    Unified,
    Split,
}

pub fn diff_state(files: &[DiffFile], layout: DiffLayout) -> DiffState {
    let mut state = DiffState::new(kit_files(files));
    set_layout(&mut state, layout);
    state
}

// Why: the state keeps its layout and folds across a refresh of the files.
pub fn set_files(state: &mut DiffState, files: &[DiffFile]) {
    state.set_files(kit_files(files));
}

pub fn set_layout(state: &mut DiffState, layout: DiffLayout) {
    state.set_mode(match layout {
        DiffLayout::Unified => DiffMode::Unified,
        DiffLayout::Split => DiffMode::Split,
    });
}

pub fn layout(state: &DiffState) -> DiffLayout {
    match state.mode() {
        DiffMode::Split => DiffLayout::Split,
        _ => DiffLayout::Unified,
    }
}

/// How a diff view draws. It fills the height its parent gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffView {
    key: String,
}

impl DiffView {
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into() }
    }

    // Why: rune-kit tints its rows, gutters and word changes from the kit's
    // success and danger hues, so those carry the diff colours here.
    pub fn kit(t: &Tokens) -> Kit {
        let mut kit = t.kit.clone();
        let d = &t.diff;
        kit.c.success.icon = d.added_fg;
        kit.c.success.fg = d.added_fg;
        kit.c.danger.icon = d.removed_fg;
        kit.c.danger.fg = d.removed_fg;
        kit
    }

    pub fn view<S: 'static>(
        &self,
        state: &S,
        t: &Tokens,
        get: impl Fn(&S) -> &DiffState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DiffState + 'static,
    ) -> El {
        let kit = Self::kit(t);
        KitDiffView::new(get, get_mut)
            .key(self.key.clone())
            .syntax_theme(syntax_theme(t))
            .scroll_bar(true)
            .build(state, &kit)
    }
}
