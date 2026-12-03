//! What Settings is made of: its pages, the device it is shown on, and the
//! facts and rows each page reads. A host converts what it holds into these;
//! nothing here names an engine, a store or a client.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::SettingsSay;

/// A page of Settings, in the order the list shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsSection {
    Account,
    Models,
    Agents,
    Servers,
    Permissions,
    Appearance,
    Notifications,
    Shortcuts,
    Updates,
    About,
}

/// Something a page needs of the device to be of any use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Input {
    Keyboard,
}

impl SettingsSection {
    pub const ALL: [Self; 10] = [
        Self::Account,
        Self::Models,
        Self::Agents,
        Self::Servers,
        Self::Permissions,
        Self::Appearance,
        Self::Notifications,
        Self::Shortcuts,
        Self::Updates,
        Self::About,
    ];

    #[must_use]
    pub fn title(self) -> &'static str {
        self.title_in(Locale::En)
    }

    #[must_use]
    pub fn title_in(self, locale: Locale) -> &'static str {
        match self {
            Self::Account => SettingsSay::SecAccount,
            Self::Models => SettingsSay::SecModels,
            Self::Agents => SettingsSay::SecAgents,
            Self::Servers => SettingsSay::SecServers,
            Self::Permissions => SettingsSay::SecPermissions,
            Self::Appearance => SettingsSay::SecAppearance,
            Self::Notifications => SettingsSay::SecNotifications,
            Self::Shortcuts => SettingsSay::SecShortcuts,
            Self::Updates => SettingsSay::SecUpdates,
            Self::About => SettingsSay::SecAbout,
        }
        .text(locale)
    }

    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Models => "models",
            Self::Agents => "agents",
            Self::Servers => "servers",
            Self::Permissions => "permissions",
            Self::Appearance => "appearance",
            Self::Notifications => "notifications",
            Self::Shortcuts => "shortcuts",
            Self::Updates => "updates",
            Self::About => "about",
        }
    }

    // Why: a page of keyboard shortcuts is for a device with a keyboard.
    #[must_use]
    pub const fn needs(self) -> Option<Input> {
        match self {
            Self::Shortcuts => Some(Input::Keyboard),
            _ => None,
        }
    }
}

/// The shape of the device Settings is shown on, which its words name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FormFactor {
    #[default]
    Desktop,
    Phone,
}

impl FormFactor {
    #[must_use]
    pub const fn words(self) -> SettingsSay {
        match self {
            Self::Desktop => SettingsSay::ThisWindow,
            Self::Phone => SettingsSay::ThisPhone,
        }
    }
}

/// The device Settings is shown on: its shape and what it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Device {
    pub form: FormFactor,
    pub keyboard: bool,
}

impl Device {
    pub const DESKTOP: Self = Self {
        form: FormFactor::Desktop,
        keyboard: true,
    };
    pub const PHONE: Self = Self {
        form: FormFactor::Phone,
        keyboard: false,
    };

    #[must_use]
    pub const fn has(self, input: Input) -> bool {
        match input {
            Input::Keyboard => self.keyboard,
        }
    }

    #[must_use]
    pub const fn offers(self, section: SettingsSection) -> bool {
        match section.needs() {
            Some(input) => self.has(input),
            None => true,
        }
    }

    #[must_use]
    pub fn name(self, locale: Locale) -> &'static str {
        self.form.words().text(locale)
    }
}

impl Default for Device {
    fn default() -> Self {
        Self::DESKTOP
    }
}

/// The colour scheme the person picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    #[must_use]
    pub const fn dark(self) -> Option<bool> {
        match self {
            Self::System => None,
            Self::Light => Some(false),
            Self::Dark => Some(true),
        }
    }
}

/// Whether motion is reduced: as the system says, or always, or never.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MotionChoice {
    #[default]
    System,
    Reduced,
    Full,
}

impl MotionChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::Reduced, Self::Full];

    #[must_use]
    pub const fn reduced(self, system: bool) -> bool {
        match self {
            Self::System => system,
            Self::Reduced => true,
            Self::Full => false,
        }
    }
}

/// A step of the type scale from the theme's own size, which is 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct TextStep(i8);

impl TextStep {
    const MIN: i8 = -1;
    const MAX: i8 = 3;
    pub const ALL: [Self; 5] = [Self(Self::MIN), Self(0), Self(1), Self(2), Self(Self::MAX)];

    #[must_use]
    pub fn new(step: i8) -> Self {
        Self(step.clamp(Self::MIN, Self::MAX))
    }

    #[must_use]
    pub const fn get(self) -> i8 {
        self.0
    }
}
