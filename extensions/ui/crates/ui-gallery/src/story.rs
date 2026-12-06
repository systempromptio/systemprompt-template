//! A story: one component in one state, drawn from the tokens alone.

use systemprompt_ui_components::diff::{DiffLayout, State as Diff, diff_state};
use systemprompt_ui_components::palette::PaletteState;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::split::PaneState;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_components::theme::rune_kit::root;
use systemprompt_ui_components::theme::{Embedded, Tokens};
use systemprompt_ui_components::toast::ToastQueue;

// Why: room for an overlay below or beside its trigger.
pub const SIZE: (f32, f32) = (720.0, 480.0);

/// A plain function of tokens and gallery state, so a story draws the same
/// way in every brand and scheme cell of the tour.
pub type View = fn(&Tokens, &Gallery) -> El;

/// One component in one state.
///
/// `id` is `<component>/<state>`; `subject` is the key of the element the story
/// is about, whose every tracked state its expectation pins; `purpose` says
/// what the story shows and is copied into the expectation. `tabs` is how many
/// Tab presses reach the state, for states that only real keyboard focus shows.
/// `size` is the size class the story draws at; the tour captures it in that
/// class's viewport, so a Compact story is judged as touch and the rest as
/// pointer.
#[derive(Debug, Clone, Copy)]
pub struct Story {
    pub id: &'static str,
    pub title: &'static str,
    pub subject: &'static str,
    pub purpose: &'static str,
    pub tabs: u8,
    pub view: View,
    pub diff: Option<fn() -> Diff>,
    pub size: SizeClass,
}

impl Story {
    pub fn component(&self) -> &'static str {
        self.id.split_once('/').map_or(self.id, |(c, _)| c)
    }

    pub fn state(&self) -> &'static str {
        self.id.split_once('/').map_or("", |(_, s)| s)
    }
}

/// The gallery's state: which story is shown, in which brand, and the text
/// the field stories edit.
#[derive(Debug)]
pub struct Gallery {
    pub story: Option<usize>,
    pub brand: Embedded,
    pub browsing: bool,
    pub empty: TextEdit,
    pub filled: TextEdit,
    pub typing: TextEdit,
    pub diff: Diff,
    pub palette: PaletteState,
    pub toasts: ToastQueue,
    pub pane: PaneState,
    pub form: systemprompt_ui_components::form::FormDraft,
    pub port: crate::stories::port::Port,
    pub graph: systemprompt_ui_components::graph::GraphState,
    pub artifact_edits: systemprompt_ui_views::inline_artifact::ArtifactEdits,
}

impl Gallery {
    pub fn new(story: Option<usize>, brand: Embedded, browsing: bool) -> Self {
        Self {
            story,
            brand,
            browsing,
            empty: TextEdit::default(),
            filled: TextEdit::new("Ada Lovelace"),
            typing: TextEdit::new("ada@exam"),
            diff: Self::seed(story),
            palette: crate::stories::kit::palette_open(),
            toasts: crate::stories::kit::toasts_seeded(),
            pane: crate::stories::kit::pane(),
            form: systemprompt_ui_components::form::FormDraft::default(),
            port: crate::stories::port::Port::default(),
            graph: systemprompt_ui_components::graph::GraphState::default(),
            artifact_edits: systemprompt_ui_views::inline_artifact::ArtifactEdits::default(),
        }
    }

    // Why: a diff view keeps its expansion and scroll in state the caller
    // stores, so a diff story seeds it when it is shown.
    pub fn seed(story: Option<usize>) -> Diff {
        story
            .and_then(|i| crate::all().get(i))
            .and_then(|s| s.diff)
            .map_or_else(|| diff_state(&[], DiffLayout::Unified), |make| make())
    }

    pub fn show(&mut self, story: usize) {
        self.story = Some(story);
        self.diff = Self::seed(Some(story));
    }
}

// Why: a story shows a state, it does not change one, so every handler is
// this one.
pub const fn ignore(_: &mut Gallery) {}

pub fn page(t: &Tokens, content: El) -> El {
    col()
        .w_full()
        .h_full()
        .fill(t.kit.c.page)
        .padding(t.layout.space.xl)
        .gap(t.layout.space.md)
        .child(content)
}

pub fn page_with(t: &Tokens, content: El, layer: Vec<El>) -> El {
    root(page(t, content), layer)
}
