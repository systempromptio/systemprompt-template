//! The hello window's words in Spanish.

use super::HelloWords;

#[must_use]
pub(super) const fn text(key: HelloWords) -> &'static str {
    match key {
        HelloWords::Greeting => "Hola desde Enterprise Demo",
        HelloWords::GreetingLabel => "Saludo",
    }
}
