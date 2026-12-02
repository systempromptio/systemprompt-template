//! Every credentials pane intent on a key or in the command palette. An
//! intent on one credential or routine takes the focused row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::intent::CredentialsIntent;
use super::model::CredentialKind;
use super::words::CredentialsWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for CredentialsIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn credentials_bindings() -> Vec<Binding<CredentialsIntent>> {
    credentials_bindings_in(Locale::En)
}

#[must_use]
pub fn credentials_bindings_in(locale: Locale) -> Vec<Binding<CredentialsIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        palette(CredentialsIntent::OpenAdd, say(W::CmdAdd)),
        palette(CredentialsIntent::CloseAdd, say(W::CmdCloseAdd)),
        palette(
            CredentialsIntent::PickKind(CredentialKind::GitToken),
            say(W::CmdGit),
        ),
        chord(CredentialsIntent::Save, "Mod+S"),
        palette(CredentialsIntent::Save, say(W::CmdSave)),
        palette(CredentialsIntent::ConfirmReplace, say(W::CmdReplace)),
        palette(CredentialsIntent::Revoke, say(W::CmdRevoke)),
        palette(CredentialsIntent::ConfirmRevoke, say(W::CmdConfirmRevoke)),
        palette(CredentialsIntent::Renew, say(W::CmdRenew)),
        palette(CredentialsIntent::OpenGrant, say(W::CmdGrant)),
        palette(CredentialsIntent::GrantTo, say(W::CmdGrantTo)),
        chord(CredentialsIntent::Dismiss, "Escape"),
        palette(CredentialsIntent::Dismiss, say(W::CmdDismiss)),
        palette(CredentialsIntent::Retry, say(W::CmdRetry)),
    ]
}
