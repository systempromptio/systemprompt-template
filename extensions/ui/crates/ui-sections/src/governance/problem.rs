//! Why a Governance request did not go through, as the page names it.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::GovernanceSay;

/// Something a host may not be able to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GovernanceCapability {
    Decisions,
    Rules,
    Access,
}

impl GovernanceCapability {
    #[must_use]
    pub const fn words(self) -> GovernanceSay {
        match self {
            Self::Decisions => GovernanceSay::CanDecisions,
            Self::Rules => GovernanceSay::CanRules,
            Self::Access => GovernanceSay::CanAccess,
        }
    }
}

/// Why a Governance request did not go through.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GovernanceProblem {
    #[error("this host does not serve {capability:?}")]
    Withheld { capability: GovernanceCapability },
    #[error("the session's sign-in was refused")]
    SignIn,
    #[error("the instance does not share governance with this account")]
    Forbidden,
    #[error("a policy of the instance refused the read")]
    Policy,
    #[error("the instance does not serve governance decisions")]
    NotServed,
    #[error("the instance asked this device to wait")]
    Limit,
    #[error("the instance needs a newer app")]
    TooOld,
    #[error("the instance cannot be reached")]
    Unreachable,
    #[error("the instance's answer could not be read")]
    Unreadable(Option<u16>),
    #[error("the settings file {0} could not be read")]
    SettingsUnreadable(String),
    #[error("the settings file {0} does not hold valid permission rules")]
    SettingsInvalid(String),
}

impl GovernanceProblem {
    // Why: a reason that stands until the host or the instance changes; the
    // page states it in place of an error.
    #[must_use]
    pub const fn is_standing(&self) -> bool {
        matches!(self, Self::Withheld { .. } | Self::NotServed)
    }

    // Why: the reason as the page states it; a withheld capability, an
    // unread answer's status and a settings file are named.
    #[must_use]
    pub fn text(&self, locale: Locale) -> String {
        let say = |key: GovernanceSay| key.text(locale).to_owned();
        match self {
            Self::Withheld { capability } => GovernanceSay::WithheldHere
                .say(locale, &[("what", capability.words().text(locale))]),
            Self::SignIn => say(GovernanceSay::SignIn),
            Self::Forbidden => say(GovernanceSay::Forbidden),
            Self::Policy => say(GovernanceSay::Policy),
            Self::NotServed => say(GovernanceSay::NotServed),
            Self::Limit => say(GovernanceSay::Limit),
            Self::TooOld => say(GovernanceSay::TooOld),
            Self::Unreachable => say(GovernanceSay::Unreachable),
            Self::Unreadable(Some(status)) => {
                GovernanceSay::Status.say(locale, &[("status", &status.to_string())])
            },
            Self::Unreadable(None) => say(GovernanceSay::Unreadable),
            Self::SettingsUnreadable(file) => {
                GovernanceSay::SettingsUnreadable.say(locale, &[("file", file)])
            },
            Self::SettingsInvalid(file) => {
                GovernanceSay::SettingsInvalid.say(locale, &[("file", file)])
            },
        }
    }
}
