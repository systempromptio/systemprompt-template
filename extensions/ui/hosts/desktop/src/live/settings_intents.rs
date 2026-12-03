//! Presses on the Settings page and its account line, applied to the live
//! state: the intents ui-views sends, and the host table that routes them.

use systemprompt_ui_views::accounts::AccountsIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::governance::GovernanceIntent;
use systemprompt_ui_views::settings::{SaveState, SettingsHost, SettingsIntent, SettingsSection};
use systemprompt_ui_views::transcript::RowRef;

use super::destinations::governance_intents;
use super::settings::{BRAND_FIXED, BRAND_KEY, installed_brand};
use super::{Effect, LiveApp, intents};

pub fn apply(app: &mut LiveApp, intent: SettingsIntent) {
    tracing::debug!(surface = "settings", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        SettingsIntent::OpenSection(section) => app.open_settings(Some(section)),
        SettingsIntent::Back => app.back(),
        SettingsIntent::SwitchInstance => super::accounts::open(app),
        SettingsIntent::SignOut => app.sign_out(),
        SettingsIntent::RenewSession => super::accounts::intent(app, AccountsIntent::RenewSession),
        SettingsIntent::CancelRenew => super::accounts::intent(app, AccountsIntent::CancelSignIn),
        SettingsIntent::SetDefaultModel(RowRef(id)) => app.choose_model(id),
        SettingsIntent::SetDefaultAgent(id) => app.choose_agent(&id),
        SettingsIntent::SetDraftAction(action) => app.settings.draft.action = action,
        SettingsIntent::AddRule => app.add_rule(),
        SettingsIntent::RemoveRule(id) => app.remove_rule(&id),
        SettingsIntent::SetTheme(choice) => app.set_theme(choice),
        SettingsIntent::SetLocale(locale) => app.set_locale(locale),
        SettingsIntent::SetBrand(brand) => {
            let state = if brand == installed_brand() {
                SaveState::Saved
            } else {
                SaveState::Refused {
                    cause: BRAND_FIXED.to_owned(),
                }
            };
            app.settings.saves.set(BRAND_KEY, state);
        },
        SettingsIntent::CopyDiagnostics => {
            let text = app.diagnostics();
            app.push(Effect::Copy(text));
        },
        SettingsIntent::RetryLoad => {
            app.settings.failure = None;
            app.read_rules();
            app.read_section();
        },
    }
}

// Why: the account section's live line carries the sync's fix and the
// instance; both are the frame's own.
pub fn governance(app: &mut LiveApp, intent: GovernanceIntent) {
    match intent {
        GovernanceIntent::FixSync(fix) => intents::frame(app, FrameIntent::FixSync(fix)),
        GovernanceIntent::OpenInstance => app.open_settings(Some(SettingsSection::Account)),
        GovernanceIntent::RetryLoad => app.settings.failure = None,
        GovernanceIntent::OpenRule(_) | GovernanceIntent::OpenRules => {
            app.open_settings(Some(SettingsSection::Permissions));
        },
        GovernanceIntent::OpenDecision(id) => governance_intents::open_decision(app, &id),
        // Why: the instance offers no access request route this host can
        // call; the press is logged so it is not silently lost.
        GovernanceIntent::AskForAccess(_) => {
            tracing::info!("access is granted on the instance; this window cannot ask for it");
        },
        // Why: the decisions' search and filters are the Governance page's.
        other @ (GovernanceIntent::SearchDecisions
        | GovernanceIntent::ClearDecisionSearch
        | GovernanceIntent::ShowAllDecisions
        | GovernanceIntent::ShowAllowed
        | GovernanceIntent::ShowDenied
        | GovernanceIntent::ShowThisSession) => governance_intents::intent(app, other),
    }
}

pub const S_HOST: SettingsHost<LiveApp> = SettingsHost {
    send: apply,
    governance,
    permission: |s| &mut s.settings.draft.permission,
    pattern: |s| &mut s.settings.draft.pattern,
    search: |s| &mut s.settings.search,
};
