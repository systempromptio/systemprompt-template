//! The shared-element id that carries a session's title from its sidebar row
//! to the session header, and the springs the frame times for long travel.

use systemprompt_engine::store::SessionId;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::Spring;

pub const SHARED_MATCH_PREFIX: &str = "session-title/";

// Why: exactly one element carries a session's `El::matched` id at a time:
// the row's title while the session is not open, the header's title while it
// is. Rune flies an element only when the one holding its id leaves the tree
// in the same commit, so the id moves with the selection rather than sitting
// on both.
#[must_use]
pub fn shared_title(id: &SessionId) -> String {
    format!("{SHARED_MATCH_PREFIX}{}", id.as_ref())
}

// Why: a theme spring is timed for a control's travel, the theme's tall row.
// Over a pane's width the same spring starts from rest so hard that its
// second frame outruns the first by more than the jerk rule allows. As
// Rune's `PaneMotion::scale_with_width` does, the token's duration grows
// with the square root of the travel over that reference, so a short travel
// keeps the token as it is and a long one eases in.
#[must_use]
pub(super) fn over_travel(t: &Tokens, spring: Spring, travel: f32) -> Spring {
    let reference = t.layout.row_tall.max(1.0);
    let scale = (travel / reference).max(1.0).sqrt();
    spring.with_duration(spring.duration * scale)
}
