//! The grouped Settings pages' words in English.

use super::PageWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: PageWords) -> &'static str {
    match key {
        PageWords::SignedInAs => "Signed in as",
        PageWords::SignedIn => "Signed in",
        PageWords::Organisation => "Organisation",
        PageWords::GroupInstance | PageWords::OnInstance => "Instance",
        PageWords::Name => "Name",
        PageWords::Address => "Address",
        PageWords::Sync => "Sync",
        PageWords::Synced | PageWords::UpToDate => "Up to date",
        PageWords::Syncing => "Syncing",
        PageWords::SyncWaiting => "Waiting to sync",
        PageWords::SyncOffline => "Offline",
        PageWords::SyncSignedOut => "Signed out",
        PageWords::SwitchInstance => "Switch instance",
        PageWords::SignOut => "Sign out",
        PageWords::SignOutNote => {
            "Signing out removes the sign-in from {{device}}. Your sessions stay on the instance."
        },
        PageWords::DefaultModel => "Default model",
        PageWords::DefaultModelNote => "A new session starts on this model.",
        PageWords::NoModelsOffered => {
            "The instance offers no models to this account; an administrator can admit one."
        },
        PageWords::Agents => "Agents",
        PageWords::AgentsNote => {
            "The agent a new chat starts with. Each one works under the instance's policy."
        },
        PageWords::NoAgentsOffered => "The instance offers no agents to this account.",
        PageWords::Servers => "Servers",
        PageWords::ServersNote => {
            "MCP servers run on the instance or on a computer. They are listed on {{device}}, which cannot start or stop them."
        },
        PageWords::NoServersOffered => "The instance provides no MCP servers.",
        PageWords::OnDevice => "This device",
        PageWords::Connecting => "Connecting",
        PageWords::ToolOne => "Connected, {{count}} tool",
        PageWords::ToolOther => "Connected, {{count}} tools",
        PageWords::CouldNotStart => "Could not start: {{cause}}",
        PageWords::NeedsSignIn => "Needs sign-in",
        PageWords::TurnedOff => "Turned off",
        PageWords::Policy => "Policy",
        PageWords::SetBy => "Set by",
        PageWords::Rules => "Rules",
        PageWords::PolicyNote => {
            "The policy {{device}} works under is set on the instance and applies to every tool call."
        },
        PageWords::ApprovalHeader => "When no rule applies",
        PageWords::ApprovalAsk => "Ask first",
        PageWords::ApprovalAllow => "Allow",
        PageWords::ApprovalDeny => "Deny",
        PageWords::ApprovalNote => "A tool call that asks first waits for you in Approvals.",
        PageWords::Scheme => "Colour scheme",
        PageWords::SchemeNote => "System follows the appearance set for {{device}}.",
        PageWords::System => "System",
        PageWords::Light => "Light",
        PageWords::Dark => "Dark",
        PageWords::TextSize => "Text size",
        PageWords::SizeSmall => "Small",
        PageWords::SizeDefault => "Default",
        PageWords::SizeLarge => "Large",
        PageWords::SizeLarger => "Larger",
        PageWords::SizeLargest => "Largest",
        PageWords::Motion => "Motion",
        PageWords::MotionReduced => "Reduced",
        PageWords::MotionFull => "Full",
        PageWords::MotionNote => {
            "Reduced keeps animation to a minimum; System follows the setting of {{device}}."
        },
        PageWords::Language => "Language",
        PageWords::ColourTheme => "Colour theme",
        PageWords::Permission => "Permission",
        PageWords::Allowed => "Allowed",
        PageWords::NotAllowed => "Not allowed",
        PageWords::NotAsked => "Not asked yet",
        PageWords::NotKnown => "Not known yet",
        PageWords::AllowPush => "Allow notifications",
        PageWords::OpenSystemSettings => "Open system settings",
        PageWords::DeniedNote => {
            "Notifications are turned off for the app in the system settings of {{device}}."
        },
        PageWords::PermissionNote => "The system decides whether the app may notify on {{device}}.",
        PageWords::Push => "Push notifications",
        PageWords::PushNote => {
            "Approvals waiting for you, replies and runs that finish reach {{device}} while the app is not in front of you."
        },
        PageWords::Categories => "What arrives",
        PageWords::CatApprovals => "Approvals",
        PageWords::CatReplies => "Replies",
        PageWords::CatRuns => "Runs",
        PageWords::CatMentions => "Mentions",
        PageWords::On => "On",
        PageWords::Off => "Off",
        PageWords::Version => "Version",
        PageWords::Build => "Build",
        PageWords::Core => "Core",
        PageWords::Status => "Status",
        PageWords::UpdateAvailable => "Update available",
        PageWords::UpdateRequired => "Update required",
        PageWords::MinimumNote => "The instance needs version {{version}} or newer on {{device}}.",
        PageWords::OpenStore => "Open the store",
        PageWords::UpdatesNote => "New versions reach {{device}} through its app store.",
        PageWords::CopyDiagnostics => "Copy diagnostics",
        PageWords::Copied => "Copied",
        PageWords::CopyNote => {
            "The version, build, core and instance address, for a support request. No credential is copied."
        },
        PageWords::Licences => "Open-source licences",
        PageWords::Instances => "Instances",
        PageWords::AddInstance => "Add an instance",
        PageWords::AddressLabel => "Instance address",
        PageWords::AddressHint => "acme.example",
        PageWords::Continue => "Continue",
        PageWords::Cancel => "Cancel",
        PageWords::SignOutAsk => "Sign out of {{instance}}?",
        PageWords::SignOutBody => {
            "The sign-in is removed from {{device}}. Sign in again to use the instance."
        },
        PageWords::SigningOut => "Signing out",
        PageWords::Loading => "Loading",
        PageWords::Retry => "Try again",
        PageWords::Checked => "{{name}}, chosen",
        PageWords::Fact => "{{name}}: {{value}}",
        PageWords::ApprovalUnknown => {
            "The instance does not tell {{device}} what happens when no rule applies."
        },
    }
}
