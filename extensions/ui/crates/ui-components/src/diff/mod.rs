//! A diff view on rune-kit's: unified or split,
//!
//! a header per file with its status and line counts, unchanged regions folded
//! with controls to expand them, and added, removed and context lines in
//! ui-theme's diff colours.
//!
//! rune-kit keeps the expansion, selection and scroll in a [`DiffState`] the
//! caller stores, which is why this component takes accessors to it.

mod header;
mod input;
mod strings;

use std::rc::Rc;

pub use header::ToggleLabels;
pub use input::{DiffContents, DiffFile, DiffHunk, DiffLine, DiffLineKind, DiffStatus, kit_files};
pub use strings::DiffWords;

use crate::code::syntax_theme;
use crate::locale::Locale;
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

pub fn set_layout(state: &mut DiffState, layout: DiffLayout) {
    state.set_mode(match layout {
        DiffLayout::Unified => DiffMode::Unified,
        DiffLayout::Split => DiffMode::Split,
    });
}

pub fn layout(state: &DiffState) -> DiffLayout {
    match state.mode() {
        DiffMode::Split => DiffLayout::Split,
        DiffMode::Unified => DiffLayout::Unified,
    }
}

/// How a diff view draws. It fills the height its parent gives it. The
/// label names the whole diff for a reader; the toggle labels name each
/// file's collapse button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffView {
    key: String,
    label: String,
    toggle: Option<ToggleLabels>,
    locale: Locale,
}

impl DiffView {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            toggle: None,
            locale: Locale::default(),
        }
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub fn toggle_labels(mut self, labels: ToggleLabels) -> Self {
        self.toggle = Some(labels);
        self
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
        let get = Rc::new(get);
        let get_mut: header::GetMut<S> = Rc::new(get_mut);
        let (read, write) = (Rc::clone(&get), Rc::clone(&get_mut));
        let header = header::Header {
            tokens: t.clone(),
            labels: self
                .toggle
                .clone()
                .unwrap_or_else(|| ToggleLabels::of(self.locale)),
            locale: self.locale,
            get_mut,
        };
        let view = KitDiffView::new(move |s: &S| read(s), move |s: &mut S| write(s))
            .key(self.key.clone())
            .syntax_theme(syntax_theme(t))
            .scroll_bar(true)
            .file_header(move |s: &S, file, collapsed| header.build(get(s), file, collapsed))
            .build(state, &kit)
            .label(self.label.clone());
        // Why: a fold opening or closing moves the lines below it; on the
        // disclosure token they travel instead of jumping.
        crate::motion::disclosure(t, view)
    }
}
