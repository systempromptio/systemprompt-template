//! Presses on the Settings page and its account line, applied to the live
//! state: the intents ui-views sends, and the host table that routes them.

use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::governance::GovernanceIntent;
use systemprompt_ui_views::settings::{SaveState, SettingsHost, SettingsIntent, SettingsSection};
use systemprompt_ui_views::signin::SignInStage;
use systemprompt_ui_views::transcript::RowRef;

use super::settings::{BRAND_FIXED, BRAND_KEY, installed_brand};
use super::{Effect, Gate, LiveApp, intents};

pub fn apply(app: &mut LiveApp, intent: SettingsIntent) {
    tracing::debug!(surface = "settings", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        SettingsIntent::OpenSection(section) => app.open_settings(Some(section)),
        SettingsIntent::Back => app.back(),
        SettingsIntent::SwitchInstance => {
            app.gate = Some(Gate::at(SignInStage::Instance {
                checking: false,
                problem: None,
            }));
        },
        SettingsIntent::SignOut => app.sign_out(),
        SettingsIntent::SetDefaultModel(RowRef(id)) => app.choose_model(id),
        SettingsIntent::SetDraftAction(action) => app.settings.draft.action = action,
        SettingsIntent::AddRule => app.add_rule(),
        // Why: no rule is listed (the policy's rules are not read here), so
        // none can be removed.
        SettingsIntent::RemoveRule(_) => {},
        SettingsIntent::SetTheme(choice) => app.set_theme(choice),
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
        SettingsIntent::RetryLoad => app.settings.failure = None,
    }
}

// Why: the account section's live line carries the sync's fix and the
// instance; both are the frame's own.
pub fn governance(app: &mut LiveApp, intent: GovernanceIntent) {
    match intent {
        GovernanceIntent::FixSync(fix) => intents::frame(app, FrameIntent::FixSync(fix)),
        GovernanceIntent::OpenInstance => app.open_settings(Some(SettingsSection::Account)),
        GovernanceIntent::RetryLoad => app.settings.failure = None,
        // Why: the live line on this page offers no rule or access request:
        // no rule is listed here.
        GovernanceIntent::AskForAccess(_)
        | GovernanceIntent::OpenRule(_)
        | GovernanceIntent::OpenRules => {},
    }
}

pub const S_HOST: SettingsHost<LiveApp> = SettingsHost {
    send: apply,
    governance,
    permission: |s| &mut s.settings.draft.permission,
    pattern: |s| &mut s.settings.draft.pattern,
    search: |s| &mut s.settings.search,
};
