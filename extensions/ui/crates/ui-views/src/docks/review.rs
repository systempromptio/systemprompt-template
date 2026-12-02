//! The review of a reverted session in the composer's place. The engine
//! makes a revert final on the next prompt, so the review says so and
//! offers Restore (the primary), and Keep writing, which lowers it to one
//! line over the composer, as the reverted strip did.

use systemprompt_ui_components::dock_frame::FrameActionKind;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::LiveRegion;
use systemprompt_ui_components::typography;

use super::frame::{Held, act, hint};
use super::request_review::{PendingReview, ReviewPhase};
use super::strings::DockWords as W;
use super::{DockHost, DockIntent};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::transcript::{RowRef, explain};

pub(super) fn held<S: 'static>(
    (t, l): (&Tokens, Locale),
    review: &PendingReview,
    size: SizeClass,
    host: DockHost<S>,
) -> Held {
    let mut held = Held::new(l, W::ReviewTitle.text(l));
    let restoring = review.in_flight();
    held.busy = restoring;
    held.lead.clone_from(&review.message);
    held.body.push(
        typography::body(t, size, W::Reverted.text(l))
            .key("review-note")
            .wrap()
            .w_full(),
    );
    if let ReviewPhase::Refused { cause } = &review.phase {
        held.body.push(
            InlineNotice::new("review-refused", explain(cause, W::NextRestore.text(l)))
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Assertive),
        );
    }
    if restoring {
        held.body.push(
            typography::meta(t, size, W::Restoring.text(l))
                .key("review-restoring")
                .role("status")
                .live_region(LiveRegion::Polite),
        );
    }
    held.actions.push(
        act(
            format!("restore-{}", review.id),
            W::Restore.text(l),
            FrameActionKind::Primary,
            host,
            DockIntent::Restore(RowRef(review.id.clone())),
        )
        .keys("Enter")
        .busy(restoring),
    );
    held.actions.push(
        act(
            "review-keep-writing",
            W::KeepWriting.text(l),
            FrameActionKind::Quiet,
            host,
            DockIntent::Collapse,
        )
        .keys("Escape")
        .disabled(restoring),
    );
    held.hints.push(hint("Enter", W::Restore.text(l)));
    held.hints.push(hint("Escape", W::KeepWriting.text(l)));
    held
}
