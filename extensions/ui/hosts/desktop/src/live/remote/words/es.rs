//! Remote control's window words in Spanish.

use super::RemoteHostWords;

#[must_use]
pub(super) const fn text(key: RemoteHostWords) -> &'static str {
    match key {
        RemoteHostWords::Title => "Control remoto",
        RemoteHostWords::Scroll => "Ajustes del control remoto",
    }
}
