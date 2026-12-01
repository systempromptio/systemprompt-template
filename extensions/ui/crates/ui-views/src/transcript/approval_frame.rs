//! Where an approval card is drawn ([`CardFrame`]) and the optional reason
//! a phone can send with Deny ([`DenyFeedback`]): a one-line field the
//! host owns, drawn at Compact under the facts while the request can still
//! be answered, and read when Deny is pressed.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, Notch};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit};

use super::approval_model::ApprovalPhase;
use super::strings;

/// Where a card is drawn: its surface's elevation and notch, the lines a
/// dock adds above and below the request, and whether the card offers
/// Always allow itself (a dock offers its own).
pub struct CardFrame {
    pub elevation: Elevation,
    pub notch: Notch,
    pub top: Vec<El>,
    pub foot: Vec<El>,
    pub widen: bool,
}

impl Default for CardFrame {
    fn default() -> Self {
        Self {
            elevation: Elevation::Raised,
            notch: Notch::Small,
            top: Vec::new(),
            foot: Vec::new(),
            widen: true,
        }
    }
}

/// The host's draft of a reason for Deny and its lens onto it. A card
/// given one draws the field at Compact, and its Deny sends
/// `TranscriptIntent::DenyWithFeedback` with the trimmed draft, `None`
/// when it is blank.
pub struct DenyFeedback<'a, S> {
    pub draft: &'a TextEdit,
    pub edit: fn(&mut S) -> &mut TextEdit,
}

impl<S> Clone for DenyFeedback<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for DenyFeedback<'_, S> {}

// Why: the reason can be typed while the request is asking or was refused,
// and stays readable, disabled, while the denial is in flight; a settled
// request or one in another step has no use for it.
pub(super) fn feedback_field<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    phase: &ApprovalPhase,
    feedback: Option<DenyFeedback<'_, S>>,
) -> Option<El> {
    let feedback = feedback.filter(|_| size.is_compact())?;
    let open = matches!(
        phase,
        ApprovalPhase::Asking | ApprovalPhase::Refused { .. } | ApprovalPhase::Denying
    );
    open.then(|| {
        TextFieldProps::new("deny-feedback", strings::FEEDBACK)
            .hint(strings::FEEDBACK_HINT)
            .disabled(matches!(phase, ApprovalPhase::Denying))
            .view(t, feedback.draft, feedback.edit)
    })
}
