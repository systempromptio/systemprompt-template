//! Why a Notifications request did not go through, as the page names it.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::NoticesSay;

/// Something a host may not be able to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    Feed,
    Older,
    Access,
    Push,
    PushSettings,
}

impl Capability {
    #[must_use]
    pub const fn words(self) -> NoticesSay {
        match self {
            Self::Feed => NoticesSay::CanFeed,
            Self::Older => NoticesSay::CanOlder,
            Self::Access => NoticesSay::CanAccess,
            Self::Push => NoticesSay::CanPush,
            Self::PushSettings => NoticesSay::CanPushSettings,
        }
    }
}

/// Why a Notifications request did not go through.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NoticesProblem {
    #[error("this host does not serve {capability:?}")]
    Withheld { capability: Capability },
    #[error("the instance has no notifications feed")]
    NotServed,
    #[error("notifications are not enabled for this device")]
    Disabled,
    #[error("the instance cannot be reached")]
    Unreachable,
    #[error("the instance asked this device to wait")]
    RateLimited,
    #[error("the instance refused to share the feed")]
    Declined,
    #[error("the instance does not serve this app")]
    HostWithheld,
    #[error("the instance's answer could not be read")]
    Unreadable,
    #[error("the notification is no longer held")]
    Gone,
    // Why: the instance's or the device's own sentence, shown as given.
    #[error("{0}")]
    Said(String),
}

impl NoticesProblem {
    // Why: the reason as the page states it; a withheld capability is named.
    #[must_use]
    pub fn text(&self, locale: Locale) -> String {
        let say = |key: NoticesSay| key.text(locale).to_owned();
        match self {
            Self::Withheld { capability } => {
                NoticesSay::WithheldHere.say(locale, &[("what", capability.words().text(locale))])
            },
            Self::NotServed => say(NoticesSay::NotServed),
            Self::Disabled => say(NoticesSay::Disabled),
            Self::Unreachable => say(NoticesSay::Unreachable),
            Self::RateLimited => say(NoticesSay::RateLimited),
            Self::Declined => say(NoticesSay::Declined),
            Self::HostWithheld => say(NoticesSay::HostWithheld),
            Self::Unreadable => say(NoticesSay::Unreadable),
            Self::Gone => say(NoticesSay::Gone),
            Self::Said(words) => words.clone(),
        }
    }
}
