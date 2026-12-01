//! Every settings intent on a key or in the command palette, in the table
//! shape the transcript's uses.

use systemprompt_screens::config::Action;
use systemprompt_ui_components::theme::Embedded;

use super::{SettingsIntent, SettingsSection, ThemeChoice, strings};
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

#[must_use]
pub fn settings_bindings() -> Vec<Binding<SettingsIntent>> {
    vec![
        chord(SettingsIntent::OpenSection(FIRST), "Mod+,"),
        palette(SettingsIntent::OpenSection(FIRST), strings::CMD_OPEN),
        chord(SettingsIntent::Back, "Escape"),
        palette(SettingsIntent::Back, strings::CMD_BACK),
        palette(SettingsIntent::SwitchInstance, strings::CMD_SWITCH),
        palette(SettingsIntent::SignOut, strings::CMD_SIGN_OUT),
        chord(SettingsIntent::SetDefaultModel, "Enter"),
        palette(SettingsIntent::SetDefaultModel, strings::CMD_MODEL),
        palette(SettingsIntent::SetDefaultAgent, strings::CMD_AGENT),
        palette(SettingsIntent::SetDraftAction(ACTION), strings::CMD_ACTION),
        chord(SettingsIntent::AddRule, "Mod+Enter"),
        palette(SettingsIntent::AddRule, strings::CMD_ADD),
        chord(SettingsIntent::RemoveRule, "Mod+Backspace"),
        palette(SettingsIntent::RemoveRule, strings::CMD_REMOVE),
        palette(SettingsIntent::SetTheme(SCHEME), strings::CMD_THEME),
        palette(SettingsIntent::SetBrand(BRAND), strings::CMD_BRAND),
        palette(SettingsIntent::CopyDiagnostics, strings::CMD_COPY),
        chord(SettingsIntent::RetryLoad, "Mod+R"),
        palette(SettingsIntent::RetryLoad, strings::CMD_RETRY),
    ]
}
