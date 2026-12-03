//! The deck editor, as the web workspace draws a presentation:
//!
//! the tool row of icon groups, the filmstrip rail of slide thumbnails with
//! a drag-to-reorder list and an add button at its end, the stage where a shape
//! is selected, moved and resized by its grips with snapping and its text
//! edited in place, the slide's layout and speaker notes, and Present, the deck
//! full screen one slide at a time. State arrives as a typed [`SlideDeck`]; an
//! edit leaves as a typed [`SlideOp`] for the host to write into the live
//! replica.

mod bindings;
mod filmstrip;
mod geometry;
mod model;
mod notes;
mod ops;
mod present;
mod shape;
mod stage;
mod state;
mod steps;
mod tools;
mod words;

pub use bindings::slides_bindings;
pub use geometry::{
    DeckFrame, DeckScale, FrameHandle, MIN_SIDE, SLIDE_HEIGHT, SLIDE_WIDTH, fitted_image,
    next_frame, snap,
};
pub use model::{
    DeckLayout, DeckParagraph, DeckPeer, DeckShape, DeckShapeKind, DeckSlide, SlideDeck,
};
pub use ops::{SlideOp, paragraph_ops, splice};
pub use present::slides_present;
pub use stage::slides_view;
pub use state::{FrameDrag, SlidesOutcome, SlidesRequest, SlidesState};

use systemprompt_ui_components::size_class::SizeClass;

use crate::transcript::RowRef;

pub const SLIDES_KEY: &str = "slides";
pub const PRESENT_KEY: &str = "slides-presenting";

/// What a press or a key in the deck asks for. An intent on one slide or
/// shape takes its row; the rest act on the slide shown and the shape
/// selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlidesIntent {
    PickSlide(RowRef),
    PreviousSlide,
    NextSlide,
    FirstSlide,
    LastSlide,
    AddSlide,
    DuplicateSlide,
    DeleteSlide,
    MoveSlideEarlier,
    MoveSlideLater,
    AddTextBox,
    // Why: the host answers with the platform's picker, uploads the
    // picture, and writes [`SlideOp::InsertImage`] at [`fitted_image`].
    AddImage,
    SelectShape(RowRef),
    NextShape,
    ClearSelection,
    EditText,
    DeleteShape,
    // Why: the host maps these two to the platform's Present request,
    // which takes the window full screen and gives it back.
    Present,
    ExitPresent,
}

/// The host's state and deck, lent together for one change.
#[derive(Debug)]
pub struct SlidesAccess<'a> {
    pub state: &'a mut SlidesState,
    pub deck: &'a SlideDeck,
}

/// What a host does for the deck view: lend its state and deck, write an
/// edit into the replica (the deck it lends next reads it), and carry out a
/// platform request.
pub trait SlidesHost: 'static {
    fn slides(&mut self) -> SlidesAccess<'_>;
    fn apply(&mut self, op: SlideOp);
    fn request(&mut self, request: SlidesRequest);
}

/// The room the host gives the deck view, in points, and its size class.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlidesRoom {
    pub size: SizeClass,
    pub width: f32,
    pub height: f32,
}

// Why: one intent carried out: the state moves, each edit goes to the host
// and the deck it then lends puts the state back in range.
pub fn dispatch<S: SlidesHost>(s: &mut S, intent: &SlidesIntent) {
    let out = {
        let a = s.slides();
        a.state.act(a.deck, intent)
    };
    for op in out.ops {
        s.apply(op);
    }
    let a = s.slides();
    a.state.refresh(a.deck);
    if let Some(request) = out.request {
        s.request(request);
    }
}

// Why: the open text's latest change, written as the smallest edits.
pub(super) fn typed<S: SlidesHost>(s: &mut S) {
    let ops = {
        let a = s.slides();
        a.state.typed(a.deck)
    };
    for op in ops {
        s.apply(op);
    }
}

pub(super) fn send<S: SlidesHost>(s: &mut S, op: Option<SlideOp>) {
    if let Some(op) = op {
        s.apply(op);
        let a = s.slides();
        a.state.refresh(a.deck);
    }
}
