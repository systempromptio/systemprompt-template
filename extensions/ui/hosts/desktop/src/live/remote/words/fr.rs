//! Remote control's window words in French.

use super::RemoteHostWords;

#[must_use]
pub(super) const fn text(key: RemoteHostWords) -> &'static str {
    match key {
        RemoteHostWords::Title => "Contrôle à distance",
        RemoteHostWords::Scroll => "Réglages du contrôle à distance",
    }
}
