//! The budget a chats call answers within, and how a route the instance
//! does not mount reads: Withheld at once, not a refusal or a timeout.

use std::time::Duration;

use systemprompt_device_members::routines::chats::ChatsError;

// Why: long enough for a signed-in instance to answer a page, well short of
// the transport's own thirty seconds.
pub const BUDGET: Duration = Duration::from_secs(8);

// Why: a route the instance does not mount answers its own 404, 405 or 501
// with no chat fault, or a page that is not JSON; neither is a chat refusal.
#[must_use]
pub const fn route_missing(error: &ChatsError) -> bool {
    match error {
        ChatsError::Refused { status, key } => key.is_empty() && matches!(status, 404 | 405 | 501),
        ChatsError::Protocol { .. } => true,
        _ => false,
    }
}
