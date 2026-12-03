//! The file header of a diff view: a collapse button, the path, the status
//! word and the line counts. rune-kit's own header draws its toggle as a
//! pressable row that takes no focus, so the keyboard could not reach it;
//! this one is an icon button, keyed per file, and a Tab stop.

use std::rc::Rc;

use super::strings::DiffWords;
use crate::locale::{Catalogue, Locale};
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row, text};
use crate::theme::rune_kit::diff::{DiffState, FileStatus};
use crate::theme::rune_kit::{ControlSize, IconButton, IconButtonVariant};

pub(super) type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut DiffState>;

/// The words a header reads out: the toggle's name when the file is shown
/// and when it is collapsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToggleLabels {
    pub collapse: String,
    pub expand: String,
}

impl ToggleLabels {
    #[must_use]
    pub fn of(locale: Locale) -> Self {
        Self {
            collapse: DiffWords::Collapse.text(locale).to_owned(),
            expand: DiffWords::Expand.text(locale).to_owned(),
        }
    }
}

impl Default for ToggleLabels {
    fn default() -> Self {
        Self::of(Locale::default())
    }
}

const fn status_word(status: FileStatus) -> Option<DiffWords> {
    match status {
        FileStatus::Added => Some(DiffWords::Added),
        FileStatus::Deleted => Some(DiffWords::Deleted),
        FileStatus::Renamed => Some(DiffWords::Renamed),
        FileStatus::Copied => Some(DiffWords::Copied),
        FileStatus::Modified => None,
    }
}

// Why: every file header of one diff view shares the tokens, the toggle's
// words and the way to the caller's diff state.
pub(super) struct Header<S> {
    pub(super) tokens: Tokens,
    pub(super) labels: ToggleLabels,
    pub(super) locale: Locale,
    pub(super) get_mut: GetMut<S>,
}

impl<S: 'static> Header<S> {
    pub(super) fn build(&self, st: &DiffState, file: usize, collapsed: bool) -> El {
        let (t, labels) = (&self.tokens, &self.labels);
        let get_mut = Rc::clone(&self.get_mut);
        let k = &t.kit;
        let s = &t.layout.space;
        let Some(diff) = st.files().get(file) else {
            return row();
        };
        let (glyph, name) = if collapsed {
            (k.glyph.triangle_right, labels.expand.clone())
        } else {
            (k.glyph.triangle_down, labels.collapse.clone())
        };
        let toggle = IconButton::new(glyph)
            .variant(IconButtonVariant::GhostMuted)
            .control_size(ControlSize::Small)
            .label(name)
            .on_press(move |state: &mut S| {
                let st = get_mut(state);
                st.set_collapsed(file, !st.collapsed(file));
            })
            .build(k)
            .key(format!("file{file}-toggle"))
            .expanded(!collapsed);
        let mut inner = row()
            .w_full()
            .px(s.sm)
            .gap(s.xs)
            .center_y()
            .child(toggle)
            .child(
                text(diff.path().to_owned())
                    .font(k.ty.ui)
                    .color(k.c.text_base)
                    .truncate()
                    .shrink(),
            );
        let (added, removed) = (t.diff.added_fg, t.diff.removed_fg);
        if let Some(word) = status_word(diff.status) {
            let color = match diff.status {
                FileStatus::Added => added,
                FileStatus::Deleted => removed,
                _ => k.c.text_muted,
            };
            let word = word.text(self.locale);
            inner = inner.child(text(word).font(k.ty.small).color(color));
        }
        inner = inner.child(col().grow(1.0));
        let (adds, dels) = (diff.additions(), diff.deletions());
        if adds > 0 {
            inner = inner.child(text(format!("+{adds}")).font(k.ty.small).color(added));
        }
        if dels > 0 {
            inner = inner.child(
                text(format!("\u{2212}{dels}"))
                    .font(k.ty.small)
                    .color(removed),
            );
        }
        inner
    }
}
