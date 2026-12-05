//! Every settings intent on a key or in the command palette, in the table
//! shape the transcript's uses.

use systemprompt_models::session::rules::Action;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Embedded;

use super::strings::{LookWords, Words};
use super::{SettingsIntent, SettingsSection, ThemeChoice};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for SettingsIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

// Why: from the palette, opening settings lands on its first section and
// a change of scheme or brand takes the next one; the page's own controls
// carry the exact value.
const FIRST: SettingsSection = SettingsSection::Account;
const SCHEME: ThemeChoice = ThemeChoice::System;
const BRAND: Embedded = Embedded::Systemprompt;
const ACTION: Action = Action::Ask;

// Why: the table with its palette titles in `l`.
pub(super) fn bindings_in(l: Locale) -> Vec<Binding<SettingsIntent>> {
    let w = |key: Words| key.text(l);
    vec![
        chord(SettingsIntent::OpenSection(FIRST), "Mod+,"),
        palette(SettingsIntent::OpenSection(FIRST), w(Words::CmdOpen)),
        chord(SettingsIntent::Back, "Escape"),
        palette(SettingsIntent::Back, w(Words::CmdBack)),
        palette(SettingsIntent::SwitchInstance, w(Words::Switch)),
        palette(SettingsIntent::SignOut, w(Words::CmdSignOut)),
        chord(SettingsIntent::SetDefaultModel, "Enter"),
        palette(SettingsIntent::SetDefaultModel, w(Words::CmdModel)),
        palette(SettingsIntent::SetDefaultAgent, w(Words::CmdAgent)),
        palette(SettingsIntent::SetDraftAction(ACTION), w(Words::CmdAction)),
        chord(SettingsIntent::AddRule, "Mod+Enter"),
        palette(SettingsIntent::AddRule, w(Words::CmdAdd)),
        chord(SettingsIntent::RemoveRule, "Mod+Backspace"),
        palette(SettingsIntent::RemoveRule, w(Words::CmdRemove)),
        palette(SettingsIntent::SetTheme(SCHEME), w(Words::CmdTheme)),
        palette(
            SettingsIntent::SetLocale(Locale::En),
            LookWords::AppLanguage.text(l),
        ),
        palette(SettingsIntent::SetBrand(BRAND), w(Words::CmdBrand)),
        palette(SettingsIntent::CopyDiagnostics, w(Words::Copy)),
        palette(SettingsIntent::RenewSession, w(Words::ActingRenew)),
        palette(SettingsIntent::CancelRenew, w(Words::ActingCancel)),
        chord(SettingsIntent::RetryLoad, "Mod+R"),
        palette(SettingsIntent::RetryLoad, w(Words::CmdRetry)),
    ]
}
