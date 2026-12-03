//! Why a Settings request did not go through, as the page names it.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::model::Device;
use super::words::SettingsSay;

/// Something a host may not be able to serve yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsCapability {
    Models,
    DefaultModel,
    Agents,
    DefaultAgent,
    Servers,
    Policy,
    ApprovalDefault,
    Scheme,
    ColourTheme,
    TextSize,
    Motion,
    Language,
    Push,
    Categories,
    Instances,
    AddInstance,
    Clipboard,
    Licences,
    Store,
}

impl SettingsCapability {
    // Why: each capability says why it is withheld, not only that it is.
    #[must_use]
    pub const fn words(self) -> SettingsSay {
        match self {
            Self::Models => SettingsSay::NoModels,
            Self::DefaultModel => SettingsSay::NoDefaultModel,
            Self::Agents => SettingsSay::NoAgents,
            Self::DefaultAgent => SettingsSay::NoDefaultAgent,
            Self::Servers => SettingsSay::NoServers,
            Self::Policy => SettingsSay::NoPolicy,
            Self::ApprovalDefault => SettingsSay::NoApprovalDefault,
            Self::Scheme => SettingsSay::NoScheme,
            Self::ColourTheme => SettingsSay::NoColourTheme,
            Self::TextSize => SettingsSay::NoTextSize,
            Self::Motion => SettingsSay::NoMotion,
            Self::Language => SettingsSay::NoLanguage,
            Self::Push => SettingsSay::NoPush,
            Self::Categories => SettingsSay::NoCategories,
            Self::Instances => SettingsSay::NoInstances,
            Self::AddInstance => SettingsSay::NoAddInstance,
            Self::Clipboard => SettingsSay::NoClipboard,
            Self::Licences => SettingsSay::NoLicences,
            Self::Store => SettingsSay::NoStore,
        }
    }
}

/// Why a Settings request did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SettingsProblem {
    #[error("this host does not serve {capability:?} yet")]
    Withheld { capability: SettingsCapability },
    #[error("the instance cannot be reached")]
    Offline,
    #[error("no account is signed in")]
    SignedOut,
    #[error("the choice could not be kept")]
    NotKept,
    #[error("the address is not an instance's")]
    Address,
    #[error("no instance answered at the address")]
    NoInstance,
    #[error("the session could not be ended")]
    SignOut,
    #[error("the device refused")]
    Device,
    #[error("the engine could not be read")]
    Unread,
}

impl SettingsProblem {
    #[must_use]
    pub const fn words(self) -> SettingsSay {
        match self {
            Self::Withheld { capability } => capability.words(),
            Self::Offline => SettingsSay::Offline,
            Self::SignedOut => SettingsSay::SignedOut,
            Self::NotKept => SettingsSay::NotKept,
            Self::Address => SettingsSay::BadAddress,
            Self::NoInstance => SettingsSay::NoInstance,
            Self::SignOut => SettingsSay::SignOutFailed,
            Self::Device => SettingsSay::DeviceRefused,
            Self::Unread => SettingsSay::Unread,
        }
    }

    // Why: the reason as the page states it, naming the device it is on.
    #[must_use]
    pub fn text(self, locale: Locale, device: Device) -> String {
        self.words().say(locale, &[("device", device.name(locale))])
    }
}

/// What a notice is about: the request that did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsNoticeTitle {
    Save,
    Copy,
    Open,
    Allow,
}

impl SettingsNoticeTitle {
    #[must_use]
    pub const fn words(self) -> SettingsSay {
        match self {
            Self::Save => SettingsSay::NotSaved,
            Self::Copy => SettingsSay::NotCopied,
            Self::Open => SettingsSay::NotOpened,
            Self::Allow => SettingsSay::NotAllowed,
        }
    }
}

/// A request that did not go through, for the host to show: a toast on the
/// desktop, a banner on the phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsNotice {
    pub title: SettingsNoticeTitle,
    pub problem: SettingsProblem,
}
