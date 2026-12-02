//! The hello window's words in English.

use super::HelloWords;

#[must_use]
pub(super) const fn text(key: HelloWords) -> &'static str {
    match key {
        HelloWords::Greeting => "Hello from Enterprise Demo",
        HelloWords::GreetingLabel => "Greeting",
    }
}
