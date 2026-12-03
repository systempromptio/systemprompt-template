//! What the Governance section says in English.

use super::GovernanceSay;

#[must_use]
pub(super) const fn text(key: GovernanceSay) -> &'static str {
    match key {
        GovernanceSay::SignIn => "Sign in again to read governance.",
        GovernanceSay::Forbidden => "This account may not read governance on the instance.",
        GovernanceSay::Policy => "A policy of the instance refused the read.",
        GovernanceSay::NotServed => "This instance does not serve governance decisions.",
        GovernanceSay::Limit => "The instance asked this device to wait before reading again.",
        GovernanceSay::TooOld => "The instance needs a newer version of this app.",
        GovernanceSay::Unreachable => "The instance cannot be reached.",
        GovernanceSay::Unreadable => "The instance's answer could not be read.",
        GovernanceSay::Status => "The instance answered {{status}}.",
        GovernanceSay::SettingsUnreadable => "the settings file {{file}} could not be read",
        GovernanceSay::SettingsInvalid => {
            "the settings file {{file}} does not hold valid permission rules"
        },
        GovernanceSay::WithheldHere => "{{what}} is not available on this device yet.",
        GovernanceSay::CanDecisions => "Reading governance decisions",
        GovernanceSay::CanRules => "Opening the permission rules",
        GovernanceSay::CanAccess => "Asking for access",
    }
}
