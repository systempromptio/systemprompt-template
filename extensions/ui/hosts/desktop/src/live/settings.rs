//! The Settings destination: the page ui-views draws (`settings`), fed from the
//! live state.
//!
//! The account and its instance with Switch and Sign out, the default model
//! (the one the composer sends to), the colour scheme (applied at once and
//! written to the window file as it changes), the shortcuts sheet and the
//! build's facts with a copy for a support request. Settings opens from its row
//! in the destinations and from the account row's instance button, which lands
//! on the account section.
//!
//! The permission rules are read from the settings files and written to
//! the user's (`rules`). What this window cannot do is refused where it is
//! asked, with the cause: a brand other than the one this build was started
//! with (the theme is installed once, before the window opens).

use systemprompt_harness::client::screen::governance::{InstanceName, SyncLine};
use systemprompt_ui_sections::settings::{SidebarChange, SidebarPins};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, current};
use systemprompt_ui_views::frame::{Destination, LayoutPrefs, SizeClass};
use systemprompt_ui_views::governance::{LiveLine, PolicySource};
use systemprompt_ui_views::settings::{
    AboutFacts, AccountFacts, ChatSize, ModelChoice, Pref, RuleDraft, SaveBook, SettingsOffers,
    SettingsSection, SidebarPinRow, ThemeChoice,
};
use systemprompt_ui_views::transcript::RowRef;

use super::look::Look;
use super::rules::RulesState;
use super::settings_agents::CatalogState;
pub use super::settings_intents::{S_HOST, apply, governance};
pub use super::settings_page::page;
use super::settings_servers::ServersState;
use super::{Effect, LiveApp, Page};

pub const SETTINGS_ID: &str = "settings";
const SETTINGS: &str = "Settings";

// Why: the control keys the settings views read their save state by.
pub const SCHEME_KEY: &str = "scheme";
pub const BRAND_KEY: &str = "brand";
pub const RULE_KEY: &str = "rule-add";
pub const MODEL_KEY: &str = "default-model";

pub const BRAND_FIXED: &str = "This window draws the brand it was started with; start the app with another brand to change it.";
const NO_PROJECT: &str = "No project chosen";

// Why: the brand is installed once per process, so the window offers every
// section and no brand chooser.
pub const OFFERS: SettingsOffers<'static> = SettingsOffers {
    sections: &SettingsSection::ALL,
    brand: false,
};
const SIGNED_OUT: &str = "Not signed in";

/// What settings holds between frames:
///
/// the open section (none at Compact shows the list), the colour scheme and the
/// one last written, each control's save, the rule being written, the rules as
/// last read, the shortcut search, why the last account action failed, and the
/// layout and the look, each with the one last written, and the destinations
/// pinned to the sidebar.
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
    pub layout: LayoutPrefs,
    pub written_layout: LayoutPrefs,
    pub look: Look,
    pub written_look: Look,
    pub chat_size: ChatSize,
    pub written_chat_size: ChatSize,
    pub sidebar: SidebarPins,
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

    #[must_use]
    pub fn with_layout(theme: ThemeChoice, layout: LayoutPrefs) -> Self {
        Self {
            layout,
            written_layout: layout,
            ..Self::new(theme)
        }
    }

    #[must_use]
    pub fn with_sidebar(self, sidebar: SidebarPins) -> Self {
        Self { sidebar, ..self }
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

#[must_use]
pub fn core_version() -> String {
    systemprompt_engine::VERSION.to_owned()
}

#[must_use]
pub fn about_facts() -> AboutFacts {
    let identity = systemprompt_harness_brand::identity();
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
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
            .map_or_else(
                || NO_PROJECT.to_owned(),
                |n| n.to_string_lossy().into_owned(),
            );
        let instance = active.as_ref().map_or_else(
            || InstanceName::Label(SIGNED_OUT.to_owned()),
            |row| row.name.clone(),
        );
        AccountFacts {
            line: LiveLine {
                locale: self.locale,
                instance,
                sync: active.as_ref().map_or(SyncLine::SignedOut, |row| row.sync),
                policy: PolicySource::Instance,
                scope: project,
                last: None,
            },
            host: active
                .as_ref()
                .map_or_else(String::new, |row| row.url.clone()),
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

    // Why: Settings > Appearance > Sidebar: every destination listed now,
    // pinned ones in the sidebar's order first; Settings is drawn locked by
    // the view.
    #[must_use]
    pub fn sidebar_pin_rows(&self) -> Vec<SidebarPinRow> {
        let arranged = self.arranged_destinations();
        let row = |d: Destination, pinned: bool| SidebarPinRow {
            id: d.id,
            label: d.label,
            pinned,
        };
        arranged
            .pinned
            .into_iter()
            .map(|d| row(d, true))
            .chain(arranged.more.into_iter().map(|d| row(d, false)))
            .collect()
    }

    // Why: a pin, an unpin or a step applies at once and is written; an
    // edit that changes nothing writes nothing.
    pub(super) fn set_sidebar_pins(&mut self, pref: &Pref) {
        let change = match pref {
            Pref::SidebarPin(id, true) => SidebarChange::Pin(id.clone()),
            Pref::SidebarPin(id, false) => SidebarChange::Unpin(id.clone()),
            Pref::SidebarMove(id, shift) => SidebarChange::Move(id.clone(), *shift),
            _ => return,
        };
        let listed = self.listed_destinations();
        let ids: Vec<&str> = listed.iter().map(|d| d.id.as_str()).collect();
        if self.settings.sidebar.apply(&change, &ids) {
            let prefs = self.prefs();
            self.push(Effect::SavePrefs(prefs));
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
