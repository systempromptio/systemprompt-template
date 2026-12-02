//! The window's hold on the open deck: what the deck view's host calls
//! reach, so the window's `SlidesHost` is three lines.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::editor::collab::CollabMode;
use systemprompt_ui_views::slides::{SlideOp, SlidesAccess, SlidesRequest};

use super::{DeckDesk, DeckOut};
use crate::live::drive::sheet::clock;

/// Where the window keeps the open deck, sends what it asks for, and takes
/// the window full screen for Present.
pub trait DeckSeat: 'static {
    fn deck_seat(&mut self) -> &mut Option<DeckDesk>;
    fn deck_out(&mut self, out: DeckOut);
    fn present(&mut self, on: bool);
}

// Why: the view is drawn only over an open deck; a call with none open
// lends an empty, read-only one.
pub fn slides_access<S: DeckSeat>(app: &mut S) -> SlidesAccess<'_> {
    app.deck_seat()
        .get_or_insert_with(|| {
            DeckDesk::open(String::new(), Locale::default(), CollabMode::View, 0)
        })
        .access()
}

pub fn slides_apply<S: DeckSeat>(app: &mut S, op: &SlideOp) {
    let Some(desk) = app.deck_seat().as_mut() else {
        return;
    };
    match desk.apply(clock(), op) {
        Ok(outs) => outs.into_iter().for_each(|out| app.deck_out(out)),
        Err(error) => tracing::warn!(%error, "the deck did not take the change"),
    }
}

pub fn slides_request<S: DeckSeat>(app: &mut S, request: SlidesRequest) {
    match request {
        SlidesRequest::Present => app.present(true),
        SlidesRequest::ExitPresent => app.present(false),
        SlidesRequest::PickImage { slide } => app.deck_out(DeckOut::PickImage { slide }),
    }
}
