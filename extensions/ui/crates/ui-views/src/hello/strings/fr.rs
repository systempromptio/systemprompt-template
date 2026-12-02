//! The hello window's words in French.

use super::HelloWords;

#[must_use]
pub(super) const fn text(key: HelloWords) -> &'static str {
    match key {
        HelloWords::Greeting => "Bonjour de la part d'Enterprise Demo",
        HelloWords::GreetingLabel => "Salutation",
    }
}
