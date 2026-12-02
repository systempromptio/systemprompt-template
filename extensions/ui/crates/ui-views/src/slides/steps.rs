//! The deck state's moves that edit nothing: stepping through a
//! presentation, picking a slide, and selecting and cycling shapes.

use super::SlidesIntent;
use super::model::SlideDeck;
use super::state::{SlidesOutcome, SlidesRequest, SlidesState};

impl SlidesState {
    pub(super) fn present_step(
        &mut self,
        deck: &SlideDeck,
        at: usize,
        intent: &SlidesIntent,
        out: &mut SlidesOutcome,
    ) {
        let last = deck.slides.len().saturating_sub(1);
        let next = match intent {
            SlidesIntent::NextSlide => (at + 1).min(last),
            SlidesIntent::PreviousSlide => at.saturating_sub(1),
            SlidesIntent::FirstSlide => 0,
            SlidesIntent::LastSlide => last,
            SlidesIntent::ExitPresent | SlidesIntent::ClearSelection => {
                self.presenting = None;
                self.current = at;
                out.request = Some(SlidesRequest::ExitPresent);
                return;
            },
            _ => at,
        };
        self.presenting = Some(next);
    }

    pub(super) fn pick(&mut self, deck: &SlideDeck, at: usize) {
        let at = at.min(deck.slides.len().saturating_sub(1));
        if at != self.current {
            self.selected = None;
            self.editing = None;
        }
        self.current = at;
    }

    pub(super) fn navigate(&mut self, deck: &SlideDeck, intent: &SlidesIntent) -> bool {
        let last = deck.slides.len().saturating_sub(1);
        match intent {
            SlidesIntent::PickSlide(row) => {
                if let Some(at) = deck.slides.iter().position(|s| s.id.as_str() == row.0) {
                    self.pick(deck, at);
                }
            },
            SlidesIntent::PreviousSlide => self.pick(deck, self.current.saturating_sub(1)),
            SlidesIntent::NextSlide => self.pick(deck, (self.current + 1).min(last)),
            SlidesIntent::FirstSlide => self.pick(deck, 0),
            SlidesIntent::LastSlide => self.pick(deck, last),
            SlidesIntent::SelectShape(row) => {
                let shape = self
                    .slide(deck)
                    .and_then(|s| s.shapes.iter().find(|x| x.id.as_str() == row.0));
                self.selected = shape.map(|x| x.id.clone());
                self.editing = None;
            },
            SlidesIntent::NextShape => self.next_shape(deck),
            SlidesIntent::ClearSelection => {
                self.selected = None;
                self.editing = None;
            },
            _ => return false,
        }
        true
    }

    pub(super) fn next_shape(&mut self, deck: &SlideDeck) {
        let Some(slide) = self.slide(deck) else {
            return;
        };
        let at = self
            .selected
            .as_ref()
            .and_then(|id| slide.shapes.iter().position(|s| &s.id == id))
            .map_or(0, |i| (i + 1) % slide.shapes.len().max(1));
        self.selected = slide.shapes.get(at).map(|s| s.id.clone());
        self.editing = None;
    }
}
