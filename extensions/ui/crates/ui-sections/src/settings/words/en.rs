//! What the Settings section says in English.

use super::SettingsSay;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: SettingsSay) -> &'static str {
    match key {
        SettingsSay::SecAccount => "Account and instance",
        SettingsSay::SecModels => "Models and providers",
        SettingsSay::SecAgents => "Agents and skills",
        SettingsSay::SecServers => "MCP servers",
        SettingsSay::SecPermissions => "Permission rules",
        SettingsSay::SecAppearance => "Appearance",
        SettingsSay::SecNotifications => "Notifications",
        SettingsSay::SecShortcuts => "Keyboard shortcuts",
        SettingsSay::SecUpdates => "Updates",
        SettingsSay::SecAbout => "About",
        SettingsSay::ThisWindow => "this window",
        SettingsSay::ThisPhone => "this phone",
        SettingsSay::NoModels => {
            "The models the instance offers are not listed on {{device}} yet. Each agent runs on the model the instance gives it."
        },
        SettingsSay::NoDefaultModel => "A default model cannot be chosen on {{device}} yet.",
        SettingsSay::NoAgents => "The instance's agents are not listed on {{device}} yet.",
        SettingsSay::NoDefaultAgent => {
            "A default agent cannot be chosen on {{device}} yet. Pick the agent when you start a chat."
        },
        SettingsSay::NoServers => {
            "MCP servers run on the instance or on a computer, never on {{device}}. The instance's list does not reach {{device}} yet."
        },
        SettingsSay::NoPolicy => {
            "The policy is set on the instance and is not shown on {{device}} yet."
        },
        SettingsSay::NoApprovalDefault => {
            "The instance's policy sets what a tool call does; it cannot be changed on {{device}}."
        },
        SettingsSay::NoScheme => "The colour scheme cannot be changed on {{device}} yet.",
        SettingsSay::NoColourTheme => "The colour theme cannot be changed on {{device}} yet.",
        SettingsSay::NoTextSize => "The text size cannot be changed on {{device}} yet.",
        SettingsSay::NoMotion => {
            "Motion follows the system's setting on {{device}} and cannot be changed here yet."
        },
        SettingsSay::NoLanguage => {
            "The language follows the system's on {{device}} and cannot be changed here yet."
        },
        SettingsSay::NoPush => "Notifications from the app do not reach {{device}}.",
        SettingsSay::NoCategories => {
            "Every kind of notification arrives together on {{device}}; choosing among them is not available yet."
        },
        SettingsSay::NoInstances => "The instances known to {{device}} could not be listed.",
        SettingsSay::NoAddInstance => {
            "Only one instance at a time is kept on {{device}}. Sign out, then sign in to the other instance."
        },
        SettingsSay::NoClipboard => "Copying is not available on {{device}} yet.",
        SettingsSay::NoLicences => "The open-source licences are not bundled for {{device}} yet.",
        SettingsSay::NoStore => {
            "The store page cannot be opened from {{device}} yet. Update the app from the store itself."
        },
        SettingsSay::Offline => {
            "The instance cannot be reached from {{device}}. Check the connection, then try again."
        },
        SettingsSay::SignedOut => "No account is signed in on {{device}}.",
        SettingsSay::NotKept => {
            "The choice could not be kept on {{device}}; the previous one is back."
        },
        SettingsSay::BadAddress => {
            "Enter the address of an instance, such as acme.example, to reach it from {{device}}."
        },
        SettingsSay::NoInstance => {
            "No instance answered {{device}} at that address. Check it, then try again."
        },
        SettingsSay::SignOutFailed => "The session on {{device}} could not be ended. Try again.",
        SettingsSay::DeviceRefused => "The system refused the request on {{device}}.",
        SettingsSay::Unread => "This could not be read on {{device}}. Try again.",
        SettingsSay::NotSaved => "Change not saved",
        SettingsSay::NotCopied => "Diagnostics not copied",
        SettingsSay::NotOpened => "Could not open",
        SettingsSay::NotAllowed => "Notifications not turned on",
        SettingsSay::Diagnostics => {
            "Version {{version}}\nBuild {{build}}\nCore {{core}}\nInstance {{instance}}"
        },
    }
}
