//! The Settings destination: the page ui-views draws (`settings`), fed
//! from the live state. The account and its instance with Switch and Sign
//! out, the default model (the one the composer sends to), the colour
//! scheme (applied at once and written to the window file as it changes),
//! the shortcuts sheet and the build's facts with a copy for a support
//! request. Settings opens from its row in the destinations and from the
//! account row's instance button, which lands on the account section.
//!
//! The permission rules are read from the settings files and written to
//! the user's (`rules`). What this window cannot do is refused where it is
//! asked, with the cause: a brand other than the one this build was started
//! with (the theme is installed once, before the window opens).

use systemprompt_engine::tools::FetchConfig;
use systemprompt_harness::client::screen::governance::{InstanceName, SyncLine};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme, current};
use systemprompt_ui_views::frame::{Destination, SizeClass};
use systemprompt_ui_views::governance::{LiveLine, PageLoad, PolicySource};
use systemprompt_ui_views::settings::{
    AboutFacts, AccountFacts, ModelChoice, RuleDraft, SaveBook, SaveState, SettingsModel,
    SettingsOffers, SettingsSection, ThemeChoice, settings,
};
use systemprompt_ui_views::transcript::RowRef;

pub use super::settings_intents::{S_HOST, apply, governance};
use super::rules::RulesState;
use super::{Effect, LiveApp, Page, settings_agents::CatalogState, settings_servers::ServersState};

pub const SETTINGS_ID: &str = "settings";
const SETTINGS: &str = "Settings";

// Why: the control keys the settings views read their save state by.
pub const SCHEME_KEY: &str = "scheme";
pub const BRAND_KEY: &str = "brand";
pub const RULE_KEY: &str = "rule-add";
pub const MODEL_KEY: &str = "default-model";

pub const BRAND_FIXED: &str =
    "This window draws the brand it was started with; start the app with another brand to change it.";
const NO_PROJECT: &str = "No project chosen";

// Why: the brand is installed once per process, so the window offers every
// section and no brand chooser.
pub const OFFERS: SettingsOffers<'static> = SettingsOffers {
    sections: &SettingsSection::ALL,
    brand: false,
};
const SIGNED_OUT: &str = "Not signed in";

/// What settings holds between frames: the open section (none at Compact
/// shows the list), the colour scheme and the one last written, each
/// control's save, the rule being written, the rules as last read, the
/// shortcut search and why the last account action failed.
#[derive(Debug, Clone, Default)]
pub struct SettingsState {
    pub section: Option<SettingsSection>,
    pub theme: ThemeChoice,
    pub written: ThemeChoice,
    pub saves: SaveBook,
    pub draft: RuleDraft,
    pub rules: RulesState,
    pub servers: ServersState,
    pub catalog: CatalogState,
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
        self.read_rules();
        self.read_section();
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

    pub(super) fn set_theme(&mut self, choice: ThemeChoice) {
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
                if !self.settings_open() {
                    let subject = super::toasts::ToastSubject::Settings(SettingsSection::Appearance);
                    self.toast_failure(super::toasts::PREFS_NOT_SAVED, cause.clone(), Some(subject));
                }
                self.settings.theme = self.settings.written;
                self.settings.saves.set(SCHEME_KEY, SaveState::Refused { cause });
            },
        }
    }

    pub(super) fn back(&mut self) {
        if self.settings.section.is_some()
            && SizeClass::from_width(self.window.frame.width).is_compact()
        {
            self.settings.section = None;
        } else {
            self.page = Page::Home;
        }
    }
}

pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass, reduced_motion: bool) -> El {
    let account = app.account_facts();
    let models = app.model_choices();
    let about = about_facts();
    let rules_failed = app
        .settings
        .rules
        .failed
        .as_ref()
        .filter(|_| app.settings.section == Some(SettingsSection::Permissions))
        .map(ToString::to_string);
    let load = app
        .settings
        .failure
        .clone()
        .or(rules_failed)
        .map(|cause| PageLoad::Failed { cause })
        .or_else(|| app.section_load())
        .unwrap_or(PageLoad::Ready);
    let rules = app.settings.rules.rows();
    let catalog = app.settings_catalog();
    let model = SettingsModel {
        offers: OFFERS,
        section: app.settings.section,
        load,
        account: &account,
        models: &models,
        default_model: app.model.clone().map(RowRef),
        rules: &rules,
        catalog: &catalog,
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
