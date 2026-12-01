//! The queue as the frame shows it: the held request's place ("2 of 3")
//! with Previous and Next, which step through the queue without reordering
//! it, and the words that name and announce a request.

use systemprompt_ui_components::dock_frame::{FrameActionKind, FrameQueue};

use super::bindings::{NEXT_KEYS, PREVIOUS_KEYS};
use super::frame::act;
use super::{DockHost, DockIntent, DockRequest, notice, strings};

pub(super) fn title(request: &DockRequest) -> String {
    match request {
        DockRequest::Approval(a) => a.request.title.trim().to_owned(),
        DockRequest::Question(q) => q
            .current()
            .map(|x| x.question.trim().to_owned())
            .unwrap_or_default(),
        DockRequest::Review(_) => strings::REVIEW_TITLE.to_owned(),
        DockRequest::Notice(n) => notice::title(n).to_owned(),
    }
}

pub(super) fn announce(request: &DockRequest) -> String {
    let named = title(request);
    match request {
        DockRequest::Approval(_) => strings::announce_approval(&named),
        DockRequest::Question(_) => strings::announce_question(&named),
        DockRequest::Review(_) | DockRequest::Notice(_) => strings::announce_notice(&named),
    }
}

// Why: `at` is from 0 as the slot gives it; the frame counts from 1. With
// one request there is no queue to show.
pub(super) fn queue<S: 'static>(at: usize, of: usize, host: DockHost<S>) -> Option<FrameQueue> {
    (of > 1).then(|| FrameQueue {
        at: at + 1,
        of,
        words: strings::place(at + 1, of),
        previous: act(
            "dock-previous",
            strings::PREVIOUS,
            FrameActionKind::Quiet,
            host,
            DockIntent::Previous,
        )
        .name(strings::PREVIOUS_NAMED)
        .keys(PREVIOUS_KEYS),
        next: act(
            "dock-next",
            strings::NEXT,
            FrameActionKind::Quiet,
            host,
            DockIntent::Next,
        )
        .name(strings::NEXT_NAMED)
        .keys(NEXT_KEYS),
    })
}
