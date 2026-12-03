//! Every sign-in intent on a key or in the command palette, in the table
//! shape the transcript's uses.

use super::SignInIntent;
use super::strings::HoldWords as H;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};
use systemprompt_ui_components::locale::{Catalogue, Locale};

impl IntoMake<Self> for SignInIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

// Why: the table in English, for a caller that lists it before a language
// is known.
#[must_use]
pub fn signin_bindings() -> Vec<Binding<SignInIntent>> {
    signin_bindings_in(Locale::En)
}

#[must_use]
pub fn signin_bindings_in(locale: Locale) -> Vec<Binding<SignInIntent>> {
    vec![
        chord(SignInIntent::Begin, "Enter"),
        palette(SignInIntent::Begin, H::CmdBegin.text(locale)),
        // Why: the address takes no Enter chord: the field's own submit
        // and the step's default button already send it on Return, once.
        palette(SignInIntent::SubmitAddress, H::CmdSubmit.text(locale)),
        chord(SignInIntent::ChooseInstance, "Enter"),
        palette(SignInIntent::ChooseInstance, H::CmdChoose.text(locale)),
        chord(SignInIntent::OpenBrowser, "Enter"),
        palette(SignInIntent::OpenBrowser, H::CmdBrowser.text(locale)),
        chord(SignInIntent::CopyCode, "Mod+C"),
        palette(SignInIntent::CopyCode, H::CmdCopy.text(locale)),
        chord(SignInIntent::Back, "Escape"),
        palette(SignInIntent::Back, H::CmdBack.text(locale)),
        chord(SignInIntent::Retry, "Mod+R"),
        palette(SignInIntent::Retry, H::CmdRetry.text(locale)),
        chord(SignInIntent::Continue, "Enter"),
        palette(SignInIntent::Continue, H::CmdContinue.text(locale)),
        palette(
            SignInIntent::ChooseBrowser,
            H::CmdChooseBrowser.text(locale),
        ),
        palette(
            SignInIntent::ChoosePasskey,
            H::CmdChoosePasskey.text(locale),
        ),
        palette(
            SignInIntent::ChoosePairing,
            H::CmdChoosePairing.text(locale),
        ),
        palette(SignInIntent::ScanCode, H::CmdScan.text(locale)),
        palette(SignInIntent::TypeCode, H::CmdType.text(locale)),
        palette(SignInIntent::SubmitCode, H::CmdSubmitCode.text(locale)),
        palette(SignInIntent::TrustKey, H::CmdTrust.text(locale)),
        palette(SignInIntent::SignOut, H::CmdSignOut.text(locale)),
        palette(SignInIntent::OpenUpdate, H::CmdUpdate.text(locale)),
        // Why: Escape stays Back's; cancelling a browser wait is its own
        // button and command so the two never answer one key.
        palette(SignInIntent::Cancel, H::CmdCancel.text(locale)),
        chord(SignInIntent::Finish, "Enter"),
        palette(SignInIntent::Finish, H::CmdFinish.text(locale)),
    ]
}
