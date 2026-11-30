//! The Settings destination: the page ui-views draws (`settings`), fed
//! from the live state. The account and its instance with Switch and Sign
//! out, the default model (the one the composer sends to), the colour
//! scheme (applied at once and written to the window file as it changes),
//! the shortcuts sheet and the build's facts with a copy for a support
//! request. Settings opens from its row in the destinations and from the
//! account row's instance button, which lands on the account section.
//!
//! What this window cannot do is refused where it is asked, with the cause:
//! a permission rule (rules come from the instance's policy) and a brand
//! other than the one this build was started with (the theme is installed
//! once, before the window opens).

use systemprompt_engine::tools::FetchConfig;
use systemprompt_harness::client::screen::governance::{InstanceName, SyncLine};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme, current};
use systemprompt_ui_views::frame::{Destination, FrameIntent, SizeClass};
use systemprompt_ui_views::governance::{GovernanceIntent, LiveLine, PageLoad, PolicySource};
use systemprompt_ui_views::settings::{
    AboutFacts, AccountFacts, ModelChoice, RuleDraft, SaveBook, SaveState, SettingsHost,
    SettingsIntent, SettingsModel, SettingsSection, ThemeChoice, settings, validate,
};
use systemprompt_ui_views::signin::SignInStage;
use systemprompt_ui_views::transcript::RowRef;

use super::{Effect, Gate, LiveApp, Page, intents};

pub const SETTINGS_ID: &str = "settings";
const SETTINGS: &str = "Settings";

// Why: the control keys the settings views read their save state by.
pub const SCHEME_KEY: &str = "scheme";
pub const BRAND_KEY: &str = "brand";
pub const RULE_KEY: &str = "rule-add";
pub const MODEL_KEY: &str = "default-model";

pub const RULES_OWED: &str =
    "Rules come from the instance's policy; this window does not write rules of its own yet.";
pub const BRAND_FIXED: &str =
    "This window draws the brand it was started with; start the app with another brand to change it.";
const NO_PROJECT: &str = "No project chosen";
const SIGNED_OUT: &str = "Not signed in";

/// What settings holds between frames: the open section (none at Compact
/// shows the list), the colour scheme and the one last written, each
/// control's save, the rule being written, the shortcut search and why
/// the last account action failed.
#[derive(Debug, Clone, Default)]
pub struct SettingsState {
    pub section: Option<SettingsSection>,
    pub theme: ThemeChoice,
    pub written: ThemeChoice,
    pub saves: SaveBook,
    pub draft: RuleDraft,
    pub search: TextEdit,
    pub failure: Option<String>,
}

impl SettingsState {
    #[must_use]
    pub fn new(theme: ThemeChoice) -> Self {
        Self {
            theme,
            written: theme,
            ..Self::default()
        }
    }
}

// Why: the brand the window was started with, which is the only one it
// can draw: the theme is installed once, before the window opens.
#[must_use]
pub fn installed_brand() -> Embedded {
    let id = current().id();
    Embedded::ALL
        .into_iter()
        .find(|b| UiTheme::embedded(*b).id() == id)
        .unwrap_or(Embedded::Systemprompt)
}

// Why: core's engine states its version only in the fetch tool's user
// agent; the about section reads it there until core exports the version
// on its own (requested in the lane's report).
#[must_use]
pub fn core_version() -> String {
    let agent = FetchConfig::default().user_agent;
    agent
        .rsplit_once('/')
        .map_or_else(|| agent.clone(), |(_, version)| version.to_owned())
}

#[must_use]
pub fn about_facts() -> AboutFacts {
    let identity = systemprompt_harness_brand::identity();
    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    AboutFacts {
        version: identity.version().to_owned(),
        build: format!(
            "{} {} {} {profile}",
            identity.channel().key(),
            std::env::consts::OS,
            std::env::consts::ARCH,
        ),
        core: core_version(),
    }
}

fn instance_words(name: &InstanceName) -> String {
    match name {
        InstanceName::Label(label) | InstanceName::Host(label) => label.clone(),
        InstanceName::LabelAndHost { label, host } => format!("{label} ({host})"),
    }
}

impl LiveApp {
    #[must_use]
    pub fn settings_open(&self) -> bool {
        matches!(&self.page, Page::Destination(id) if id == SETTINGS_ID)
    }

    // Why: the scheme the window draws in: the person's choice, or the
    // system's while they leave it to the system.
    #[must_use]
    pub const fn dark(&self, system: bool) -> bool {
        match self.settings.theme {
            ThemeChoice::System => system,
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
        }
    }

    // Why: Settings in the destinations, working and marked while open.
    #[must_use]
    pub fn settings_row(&self) -> Destination {
        Destination {
            id: SETTINGS_ID.to_owned(),
            label: SETTINGS.to_owned(),
            icon: &kit_glyphs::GEAR,
            count: None,
            selected: self.settings_open(),
            unavailable: None,
        }
    }

    pub fn open_settings(&mut self, section: Option<SettingsSection>) {
        self.page = Page::Destination(SETTINGS_ID.to_owned());
        self.settings.section = section;
        if self.drawer.is_open() && SizeClass::from_width(self.window.frame.width).is_compact() {
            self.drawer.close();
        }
    }

    #[must_use]
    pub fn account_facts(&self) -> AccountFacts {
        let active = self.active_instance();
        let project = self
            .project
            .as_deref()
            .and_then(|p| p.file_name())
            .map_or_else(|| NO_PROJECT.to_owned(), |n| n.to_string_lossy().into_owned());
        let instance = active.as_ref().map_or_else(
            || InstanceName::Label(SIGNED_OUT.to_owned()),
            |row| row.name.clone(),
        );
        AccountFacts {
            line: LiveLine {
                instance,
                sync: active.as_ref().map_or(SyncLine::SignedOut, |row| row.sync),
                policy: PolicySource::Instance,
                scope: project,
                last: None,
            },
            host: active.as_ref().map_or_else(String::new, |row| row.url.clone()),
            user: active.as_ref().and_then(|row| row.user.clone()),
            organisation: active.as_ref().and_then(|row| row.organisation.clone()),
        }
    }

    // Why: the instance serves every model it offers, so it is named as
    // their provider.
    #[must_use]
    pub fn model_choices(&self) -> Vec<ModelChoice> {
        let provider = self
            .active_instance()
            .map_or_else(String::new, |row| instance_words(&row.name));
        self.models
            .iter()
            .map(|m| ModelChoice {
                id: RowRef(m.id.clone()),
                name: m.name.clone(),
                provider: provider.clone(),
            })
            .collect()
    }

    #[must_use]
    pub fn diagnostics(&self) -> String {
        let about = about_facts();
        let instance = self
            .active_instance()
            .map_or_else(|| SIGNED_OUT.to_owned(), |row| row.url);
        format!(
            "Version {}\nBuild {}\nCore {}\nInstance {instance}",
            about.version, about.build, about.core
        )
    }

    fn set_theme(&mut self, choice: ThemeChoice) {
        if choice == self.settings.theme {
            return;
        }
        self.settings.theme = choice;
        self.settings.saves.set(SCHEME_KEY, SaveState::Saving);
        let prefs = self.prefs();
        self.push(Effect::SavePrefs(prefs));
    }

    // Why: the window file holds the scheme; a write that failed puts back
    // the one last written and says why under the control.
    pub(super) fn prefs_saved(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.settings.written = self.settings.theme;
                self.settings.saves.set(SCHEME_KEY, SaveState::Saved);
            },
            Err(cause) => {
                self.settings.theme = self.settings.written;
                self.settings.saves.set(SCHEME_KEY, SaveState::Refused { cause });
            },
        }
    }

    pub(super) fn signed_out(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => self.settings.failure = None,
            Err(cause) => self.settings.failure = Some(cause),
        }
    }

    fn sign_out(&mut self) {
        if let Some(id) = self.accounts.active.clone() {
            self.settings.failure = None;
            self.push(Effect::SignOut(id));
        }
    }

    fn add_rule(&mut self) {
        self.settings.draft.tried = true;
        if validate(&self.settings.draft, &[]).is_empty() {
            let cause = RULES_OWED.to_owned();
            self.settings.saves.set(RULE_KEY, SaveState::Refused { cause });
        }
    }

    fn back(&mut self) {
        if self.settings.section.is_some()
            && SizeClass::from_width(self.window.frame.width).is_compact()
        {
            self.settings.section = None;
        } else {
            self.page = Page::Home;
        }
    }
}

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

/// The page itself, from the live state.
pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass, reduced_motion: bool) -> El {
    let account = app.account_facts();
    let models = app.model_choices();
    let about = about_facts();
    let load = app
        .settings
        .failure
        .clone()
        .map_or(PageLoad::Ready, |cause| PageLoad::Failed { cause });
    let model = SettingsModel {
        section: app.settings.section,
        load,
        account: &account,
        models: &models,
        default_model: app.model.clone().map(RowRef),
        rules: &[],
        draft: &app.settings.draft,
        theme: app.settings.theme,
        brand: installed_brand(),
        about: &about,
        search: &app.settings.search,
        saves: &app.settings.saves,
        reduced_motion,
    };
    settings(t, &model, size, S_HOST)
}
