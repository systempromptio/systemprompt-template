//! Every sign-in intent on a key or in the command palette, in the table
//! shape the transcript's uses.

use super::{SignInIntent, strings};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for SignInIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn signin_bindings() -> Vec<Binding<SignInIntent>> {
    vec![
        chord(SignInIntent::Begin, "Enter"),
        palette(SignInIntent::Begin, strings::CMD_BEGIN),
        chord(SignInIntent::SubmitAddress, "Enter"),
        palette(SignInIntent::SubmitAddress, strings::CMD_SUBMIT),
        chord(SignInIntent::ChooseInstance, "Enter"),
        palette(SignInIntent::ChooseInstance, strings::CMD_CHOOSE),
        chord(SignInIntent::OpenBrowser, "Enter"),
        palette(SignInIntent::OpenBrowser, strings::CMD_BROWSER),
        chord(SignInIntent::CopyCode, "Mod+C"),
        palette(SignInIntent::CopyCode, strings::CMD_COPY),
        chord(SignInIntent::Back, "Escape"),
        palette(SignInIntent::Back, strings::CMD_BACK),
        chord(SignInIntent::Retry, "Mod+R"),
        palette(SignInIntent::Retry, strings::CMD_RETRY),
        chord(SignInIntent::Continue, "Enter"),
        palette(SignInIntent::Continue, strings::CMD_CONTINUE),
    ]
}
