//! The hello window's words in Dutch.

use super::HelloWords;

#[must_use]
pub(super) const fn text(key: HelloWords) -> &'static str {
    match key {
        HelloWords::Greeting => "Hallo vanuit Enterprise Demo",
        HelloWords::GreetingLabel => "Begroeting",
    }
}
