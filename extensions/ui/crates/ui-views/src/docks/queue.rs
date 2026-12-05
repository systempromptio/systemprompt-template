//! The queue as the frame shows it: the held request's place ("2 of 3")
//! with Previous and Next, which step through the queue without reordering
//! it, and the words that name and announce a request.

use systemprompt_ui_components::dock_frame::{FrameActionKind, FrameQueue};

use super::bindings::{NEXT_KEYS, PREVIOUS_KEYS};
use super::frame::act;
use super::strings::{self, DockWords as W};
use super::{DockHost, DockIntent, DockRequest, notice};
use systemprompt_ui_components::locale::{Catalogue, Locale};

pub(super) fn title(l: Locale, request: &DockRequest) -> String {
    match request {
        DockRequest::Approval(a) => a.request.title.trim().to_owned(),
        DockRequest::Question(q) => q
            .current()
            .map(|x| x.question.trim().to_owned())
            .unwrap_or_default(),
        DockRequest::Review(_) => W::ReviewTitle.text(l).to_owned(),
        DockRequest::Notice(n) => notice::title(l, n).to_owned(),
        DockRequest::ArtifactAction(a) => a.label.trim().to_owned(),
    }
}

pub(super) fn announce(l: Locale, request: &DockRequest) -> String {
    let named = title(l, request);
    match request {
        DockRequest::Approval(_) | DockRequest::ArtifactAction(_) => {
            W::AnnounceApproval.say(l, &[("title", &named)])
        },
        DockRequest::Question(_) => W::AnnounceQuestion.say(l, &[("question", &named)]),
        DockRequest::Review(_) | DockRequest::Notice(_) => {
            W::AnnounceNotice.say(l, &[("title", &named)])
        },
    }
}

// Why: `at` is from 0 as the slot gives it; the frame counts from 1. With
// one request there is no queue to show.
pub(super) fn queue<S: 'static>(
    l: Locale,
    (at, of): (usize, usize),
    host: DockHost<S>,
) -> Option<FrameQueue> {
    (of > 1).then(|| FrameQueue {
        at: at + 1,
        of,
        words: strings::place(l, at + 1, of),
        previous: act(
            "dock-previous",
            W::Previous.text(l),
            FrameActionKind::Quiet,
            host,
            DockIntent::Previous,
        )
        .name(W::PreviousNamed.text(l))
        .keys(PREVIOUS_KEYS),
        next: act(
            "dock-next",
            W::Next.text(l),
            FrameActionKind::Quiet,
            host,
            DockIntent::Next,
        )
        .name(W::NextNamed.text(l))
        .keys(NEXT_KEYS),
    })
}
