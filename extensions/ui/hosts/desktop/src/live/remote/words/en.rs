//! Remote control's window words in English.

use super::RemoteHostWords;

#[must_use]
pub(super) const fn text(key: RemoteHostWords) -> &'static str {
    match key {
        RemoteHostWords::Title => "Remote control",
        RemoteHostWords::Scroll => "Remote control settings",
    }
}
