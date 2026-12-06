//! The settings sections' names and the appearance page's words in English.

use super::LookWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: LookWords) -> &'static str {
    match key {
        LookWords::TabAccount => "Account",
        LookWords::TabModels => "Models",
        LookWords::TabAgents => "Agents",
        LookWords::TabServers => "Servers",
        LookWords::TabPermissions => "Permissions",
        LookWords::TabShortcuts => "Shortcuts",
        LookWords::AboutAccount => {
            "Who is signed in, to which instance, and the policy this window works under."
        },
        LookWords::AboutModels => {
            "The models this instance offers you; the default starts every new session."
        },
        LookWords::AboutAgents => {
            "The agent each session starts with, the subagents it can call and your skills."
        },
        LookWords::AboutServers => "The MCP servers this project starts and the tools they add.",
        LookWords::AboutPermissions => {
            "What a tool may do without asking: each rule allows, asks or denies."
        },
        LookWords::AboutAppearance => {
            "The colour scheme and theme, the conversation's layout, text and motion."
        },
        LookWords::AboutNotifications => {
            "What reaches this device when the app is not in front of you."
        },
        LookWords::AboutShortcuts => "Every keyboard shortcut, found by action or by key.",
        LookWords::AboutUpdates => "The version running, its channel and how new versions arrive.",
        LookWords::AboutAbout => "The version, the build and the core this app runs on.",
        LookWords::Scheme => "Colour scheme",
        LookWords::Brand => "Brand",
        LookWords::ColourTheme => "Colour theme",
        LookWords::GroupTheme => "Theme",
        LookWords::GroupLayout => "Layout",
        LookWords::GroupConversation => "Conversation",
        LookWords::GroupText => "Text",
        LookWords::GroupMotion => "Motion",
        LookWords::GroupLanguage => "Language",
        LookWords::AppLanguage => "App language",
        LookWords::Timeline => "Timeline width",
        LookWords::FollowUp => "Follow-up",
        LookWords::CollapseLong => "Collapse long messages",
        LookWords::CollapseLongAbout => "Show the start of a long message, with a way to expand it",
        LookWords::WrapCode => "Wrap code blocks",
        LookWords::WrapCodeAbout => "Wrap long lines in code instead of scrolling sideways",
        LookWords::ShowAgent => "Show agent",
        LookWords::ShowAgentAbout => "Show the agent's name on each reply",
        LookWords::UiFont => "Interface font",
        LookWords::UiFontHint => "A font family name; leave empty for the theme's",
        LookWords::CodeFont => "Code font",
        LookWords::CodeFontHint => "A monospace family name; leave empty for the theme's",
        LookWords::ThemeFont => "Theme font",
        LookWords::FontSize => "Font size",
        LookWords::ChatSize => "Chat text size",
        LookWords::ChatNormal => "Normal",
        LookWords::ChatNormalAbout => "The conversation at the size of the rest of the window",
        LookWords::ChatLargeAbout => {
            "The conversation one step larger; the rest of the window stays as it is"
        },
        LookWords::ChatVeryLarge => "Very large",
        LookWords::ChatVeryLargeAbout => {
            "The conversation two steps larger; the rest of the window stays as it is"
        },
        LookWords::Zoom => "Zoom",
        LookWords::ReduceMotion => "Reduce motion",
        LookWords::Focused => "Focused",
        LookWords::FocusedAbout => "A narrow column, easiest for reading prose",
        LookWords::Comfortable => "Comfortable",
        LookWords::ComfortableAbout => "Room for prose and code side by side",
        LookWords::Wide => "Wide",
        LookWords::WideAbout => "The widest column, for diffs and tables",
        LookWords::Queue => "Queue",
        LookWords::QueueAbout => "A message sent during a run waits until the run ends",
        LookWords::Steer => "Steer",
        LookWords::SteerAbout => "A message sent during a run goes into the running turn",
        LookWords::System => "System",
        LookWords::SystemAbout => "Follow the system's setting",
        LookWords::MotionOn => "On",
        LookWords::MotionOnAbout => "Keep animation to a minimum",
        LookWords::MotionOff => "Off",
        LookWords::MotionOffAbout => "Show every animation",
        LookWords::SizeSmall => "Small",
        LookWords::SizeDefault => "Default",
        LookWords::ChatLarge | LookWords::SizeLarge => "Large",
        LookWords::SizeLarger => "Larger",
        LookWords::SizeLargest => "Largest",
        LookWords::ZoomPercent => "{{percent}}%",
        LookWords::Light => "Light",
        LookWords::Dark => "Dark",
        LookWords::GroupSidebar => "Sidebar",
        LookWords::SidebarAbout => {
            "Pinned destinations show in the sidebar in this order; the rest are under More."
        },
        LookWords::SidebarMoveUp => "Move up",
        LookWords::SidebarMoveDown => "Move down",
        LookWords::SidebarSettingsLocked => "Always shown last",
        LookWords::SidebarSettings => "Settings",
    }
}
