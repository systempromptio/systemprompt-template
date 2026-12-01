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
        // Why: the address takes no Enter chord: the field's own submit
        // and the step's default button already send it on Return, once.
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
        palette(SignInIntent::ChooseBrowser, strings::CMD_CHOOSE_BROWSER),
        palette(SignInIntent::ChoosePasskey, strings::CMD_CHOOSE_PASSKEY),
        palette(SignInIntent::ChoosePairing, strings::CMD_CHOOSE_PAIRING),
        palette(SignInIntent::ScanCode, strings::CMD_SCAN),
        palette(SignInIntent::TypeCode, strings::CMD_TYPE),
        palette(SignInIntent::SubmitCode, strings::CMD_SUBMIT_CODE),
        palette(SignInIntent::TrustKey, strings::CMD_TRUST),
        palette(SignInIntent::SignOut, strings::CMD_SIGN_OUT),
        palette(SignInIntent::OpenUpdate, strings::CMD_UPDATE),
    ]
}
