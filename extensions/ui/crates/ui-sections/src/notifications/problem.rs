//! Why a Notifications request did not go through, as the page names it.

use std::sync::Arc;

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::NoticesSay;

/// Something a host may not be able to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NotificationsCapability {
    Feed,
    Older,
    Access,
    Push,
    PushSettings,
}

impl NotificationsCapability {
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
#[derive(Debug, Clone, thiserror::Error)]
pub enum NoticesProblem {
    #[error("this host does not serve {capability:?}")]
    Withheld { capability: NotificationsCapability },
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
    #[error("{0}")]
    Failed(#[source] Arc<dyn std::error::Error + Send + Sync>),
}

impl PartialEq for NoticesProblem {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Withheld { capability: a }, Self::Withheld { capability: b }) => a == b,
            (Self::NotServed, Self::NotServed)
            | (Self::Disabled, Self::Disabled)
            | (Self::Unreachable, Self::Unreachable)
            | (Self::RateLimited, Self::RateLimited)
            | (Self::Declined, Self::Declined)
            | (Self::HostWithheld, Self::HostWithheld)
            | (Self::Unreadable, Self::Unreadable)
            | (Self::Gone, Self::Gone) => true,
            (Self::Said(a), Self::Said(b)) => a == b,
            (Self::Failed(a), Self::Failed(b)) => std::ptr::addr_eq(Arc::as_ptr(a), Arc::as_ptr(b)),
            _ => false,
        }
    }
}

impl Eq for NoticesProblem {}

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
            Self::Failed(cause) => cause.to_string(),
        }
    }
}
