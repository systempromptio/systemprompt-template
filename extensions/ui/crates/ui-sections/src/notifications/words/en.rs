//! What the Notifications section says in English.

use super::NoticesSay;

#[must_use]
pub(super) const fn text(key: NoticesSay) -> &'static str {
    match key {
        NoticesSay::NotServed => "This instance has no notifications feed.",
        NoticesSay::Disabled => "Notifications are not enabled for this device.",
        NoticesSay::Unreachable => "The instance cannot be reached.",
        NoticesSay::RateLimited => "The instance asked this device to wait before reading again.",
        NoticesSay::Declined => "The instance refused to share your notifications.",
        NoticesSay::HostWithheld => "The instance does not serve this app.",
        NoticesSay::Unreadable => "The instance's answer could not be read.",
        NoticesSay::Gone => "This notification is no longer on the instance.",
        NoticesSay::Elsewhere => "a page on the instance",
        NoticesSay::WithheldHere => "{{what}} is not available on this device yet.",
        NoticesSay::CanFeed => "Reading notifications",
        NoticesSay::CanOlder => "Reading older notifications",
        NoticesSay::CanAccess => "Asking for access",
        NoticesSay::CanPush => "Push notifications",
        NoticesSay::CanPushSettings => "Opening the notification settings",
    }
}
