//! Remote control's window words in Dutch.

use super::RemoteHostWords;

#[must_use]
pub(super) const fn text(key: RemoteHostWords) -> &'static str {
    match key {
        RemoteHostWords::Title => "Bediening op afstand",
        RemoteHostWords::Scroll => "Instellingen voor bediening op afstand",
    }
}
