//! The shared-element id that carries a session's title from its sidebar row
//! to the session header.

use systemprompt_engine::store::SessionId;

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
