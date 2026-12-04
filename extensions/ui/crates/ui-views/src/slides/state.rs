//! What the host keeps for the deck view between frames: the slide shown,
//! the shape selected and the one whose text is open, a grip in flight, the
//! filmstrip's drag, and the slide a presentation stands on. Each intent
//! moves it and answers the edits and the platform requests it makes.

use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::SlidesIntent;
use super::geometry::{DeckFrame, FrameHandle, next_frame, snap};
use super::model::{DeckSlide, SlideDeck};
use super::ops::{SlideOp, paragraph_ops};
use super::words::SlidesWords as W;

/// What the platform does for the deck: pick a picture, or take the window
/// full screen and give it back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlidesRequest {
    PickImage { slide: DocumentNodeId },
    Present,
    ExitPresent,
}

/// The edits and the request one intent makes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SlidesOutcome {
    pub ops: Vec<SlideOp>,
    pub request: Option<SlidesRequest>,
}

/// A grip held: the shape, which grip, its frame at the press and now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameDrag {
    pub shape: DocumentNodeId,
    pub handle: FrameHandle,
    pub start: DeckFrame,
    pub live: DeckFrame,
}

/// The deck view's state.
#[derive(Debug, Clone, Default)]
pub struct SlidesState {
    pub(super) current: usize,
    pub(super) selected: Option<DocumentNodeId>,
    pub(super) editing: Option<DocumentNodeId>,
    pub(super) text: TextEdit,
    pub(super) presenting: Option<usize>,
    pub(super) film: DragState,
    pub(super) drag: Option<FrameDrag>,
    pub(super) more_open: bool,
}

impl SlidesState {
    #[must_use]
    pub const fn current(&self) -> usize {
        self.current
    }

    #[must_use]
    pub const fn presenting(&self) -> Option<usize> {
        self.presenting
    }

    #[must_use]
    pub const fn selected(&self) -> Option<&DocumentNodeId> {
        self.selected.as_ref()
    }

    #[must_use]
    pub const fn editing(&self) -> Option<&DocumentNodeId> {
        self.editing.as_ref()
    }

    #[must_use]
    pub const fn drag(&self) -> Option<&FrameDrag> {
        self.drag.as_ref()
    }

    pub(super) const fn film_mut(&mut self) -> &mut DragState {
        &mut self.film
    }

    pub(super) const fn text_mut(&mut self) -> &mut TextEdit {
        &mut self.text
    }

    pub(super) fn slide<'d>(&self, deck: &'d SlideDeck) -> Option<&'d DeckSlide> {
        deck.slide(self.current)
    }

    // Why: after the deck changes under the view (an op applied): the slide
    // shown stays in range and a vanished shape drops its selection.
    pub fn refresh(&mut self, deck: &SlideDeck) {
        let last = deck.slides.len().saturating_sub(1);
        self.current = self.current.min(last);
        self.presenting = self.presenting.map(|at| at.min(last));
        let here = |id: &DocumentNodeId| deck.shape(self.current, id).is_some();
        if !self.selected.as_ref().is_some_and(here) {
            self.selected = None;
        }
        if !self.editing.as_ref().is_some_and(here) {
            self.editing = None;
        }
    }

    // Why: a remote update landed: as [`Self::refresh`], and an open text
    // takes the change it did not make, its caret kept where it fits.
    pub fn remote(&mut self, deck: &SlideDeck) {
        self.refresh(deck);
        match self
            .editing
            .as_ref()
            .and_then(|id| deck.shape(self.current, id))
        {
            Some(shape) => {
                let joined = shape.joined();
                if joined != self.text.text {
                    let mut caret = self.text.focus.min(joined.len());
                    while !joined.is_char_boundary(caret) {
                        caret -= 1;
                    }
                    self.text = TextEdit::new(joined);
                    self.text.anchor = caret;
                    self.text.focus = caret;
                    self.text.focused = true;
                }
            },
            None => self.editing = None,
        }
    }

    // Why: the edits the open text's latest change makes, against the
    // paragraphs the deck holds now.
    #[must_use]
    pub fn typed(&self, deck: &SlideDeck) -> Vec<SlideOp> {
        self.editing
            .as_ref()
            .and_then(|id| deck.shape(self.current, id))
            .map_or_else(Vec::new, |shape| {
                paragraph_ops(&shape.paragraphs, &self.text.text)
            })
    }

    pub fn grab(&mut self, shape: DocumentNodeId, handle: FrameHandle, start: DeckFrame) {
        self.selected = Some(shape.clone());
        self.drag = Some(FrameDrag {
            shape,
            handle,
            start,
            live: start,
        });
    }

    pub fn follow(&mut self, (dx, dy): (i64, i64), guides: &[DeckFrame], tolerance: i64) {
        if let Some(drag) = self.drag.as_mut() {
            let moved = next_frame(drag.start, drag.handle, dx, dy);
            drag.live = snap(moved, drag.handle, guides, tolerance);
        }
    }

    // Why: a frame is written once, on release, and only when it moved.
    pub fn release(&mut self, cancelled: bool) -> Option<SlideOp> {
        let drag = self.drag.take()?;
        (!cancelled && drag.live != drag.start).then_some(SlideOp::SetFrame {
            shape: drag.shape,
            frame: drag.live,
        })
    }

    pub fn act(&mut self, deck: &SlideDeck, intent: &SlidesIntent) -> SlidesOutcome {
        let mut out = SlidesOutcome::default();
        if let Some(at) = self.presenting {
            self.present_step(deck, at, intent, &mut out);
            return out;
        }
        if !self.navigate(deck, intent) && deck.editable {
            self.edit(deck, intent, &mut out);
        }
        match intent {
            SlidesIntent::Present if !deck.slides.is_empty() => {
                self.presenting = Some(self.current);
                self.editing = None;
                out.request = Some(SlidesRequest::Present);
            },
            SlidesIntent::AddImage if deck.editable => {
                out.request = self.slide(deck).map(|s| SlidesRequest::PickImage {
                    slide: s.id.clone(),
                });
            },
            _ => {},
        }
        out
    }

    fn edit(&mut self, deck: &SlideDeck, intent: &SlidesIntent, out: &mut SlidesOutcome) {
        let Some(slide) = self.slide(deck).cloned() else {
            if matches!(intent, SlidesIntent::AddSlide) {
                out.ops.push(new_slide(deck, 0, deck.slides.first()));
            }
            return;
        };
        let id = slide.id.clone();
        let len = deck.slides.len();
        match intent {
            SlidesIntent::AddSlide => {
                out.ops
                    .push(new_slide(deck, self.current + 1, Some(&slide)));
                self.pick_ahead(self.current + 1);
            },
            SlidesIntent::DuplicateSlide => {
                out.ops.push(SlideOp::DuplicateSlide { slide: id });
                self.pick_ahead(self.current + 1);
            },
            SlidesIntent::DeleteSlide if len > 1 => {
                out.ops.push(SlideOp::DeleteSlide { slide: id });
                self.pick_ahead(self.current.min(len - 2));
            },
            SlidesIntent::MoveSlideEarlier if self.current > 0 => {
                self.current -= 1;
                out.ops.push(SlideOp::MoveSlide {
                    slide: id,
                    to: self.current,
                });
            },
            SlidesIntent::MoveSlideLater if self.current + 1 < len => {
                self.current += 1;
                out.ops.push(SlideOp::MoveSlide {
                    slide: id,
                    to: self.current,
                });
            },
            SlidesIntent::AddTextBox => out.ops.push(SlideOp::InsertTextBox {
                slide: id,
                words: W::NewText.text(deck.locale).to_owned(),
            }),
            _ => self.edit_shape(&slide, intent, out),
        }
    }

    fn pick_ahead(&mut self, at: usize) {
        self.current = at;
        self.selected = None;
        self.editing = None;
    }

    fn edit_shape(&mut self, slide: &DeckSlide, intent: &SlidesIntent, out: &mut SlidesOutcome) {
        let Some(shape) = self
            .selected
            .as_ref()
            .and_then(|id| slide.shapes.iter().find(|s| &s.id == id))
        else {
            return;
        };
        match intent {
            SlidesIntent::EditText if !shape.kind.locked() && !shape.paragraphs.is_empty() => {
                self.editing = Some(shape.id.clone());
                self.text = TextEdit::new(shape.joined());
                self.text.focused = true;
            },
            SlidesIntent::DeleteShape => {
                out.ops.push(SlideOp::DeleteShape {
                    shape: shape.id.clone(),
                });
                self.selected = None;
                self.editing = None;
            },
            _ => {},
        }
    }

    // Why: the slide moved by the filmstrip's drag or its move menu.
    #[must_use]
    pub fn reorder(&mut self, deck: &SlideDeck, from: usize, to: usize) -> Option<SlideOp> {
        if !deck.editable || from == to || to >= deck.slides.len() {
            return None;
        }
        let slide = deck.slide(from)?.id.clone();
        self.current = to;
        Some(SlideOp::MoveSlide { slide, to })
    }
}

fn new_slide(deck: &SlideDeck, at: usize, like: Option<&DeckSlide>) -> SlideOp {
    SlideOp::InsertSlide {
        at,
        title: W::NewSlideTitle.text(deck.locale).to_owned(),
        body: W::NewSlideBody.text(deck.locale).to_owned(),
        like: like.map(|s| s.id.clone()),
    }
}
