//! Every word settings shows, so the view bodies hold none.

use super::prefs::{FollowUp, MotionPref};
use super::{CatalogSource, ServerState, SettingsSection, ThemeChoice};
use crate::frame::TimelineWidth;
use crate::governance::PolicySource;

pub const SETTINGS: &str = "Settings";
pub const SECTIONS: &str = "Settings sections";
pub const BACK: &str = "Back to settings";
pub const SAVING: &str = "Saving";
pub const ROLLED_BACK: &str = "Change not saved";
pub const NEXT_SAVE: &str =
    "The previous value is back. Try the change again, or ask an administrator.";
pub const RETRY: &str = "Try again";
pub const UNAVAILABLE: &str = "Settings unavailable";

pub const ADDRESS: &str = "Address";
pub const USER: &str = "Signed in as";
pub const ORGANISATION: &str = "Organisation";
pub const SWITCH: &str = "Switch instance";
pub const SIGN_OUT: &str = "Sign out";

pub const DEFAULT_MODEL: &str = "Default model";
pub const NO_MODELS: &str =
    "The instance offers no models to this account; an administrator can admit one.";

pub const RULES: &str = "Rules";
pub const NO_RULES: &str = "No rules yet; every tool call asks first.";
pub const REMOVE: &str = "Remove rule";
pub const ADD_TITLE: &str = "New rule";
pub const PERMISSION: &str = "Permission";
pub const PERMISSION_HINT: &str = "A tool, such as bash, edit or webfetch";
pub const PATTERN: &str = "Pattern";
pub const PATTERN_HINT: &str = "What it applies to, such as git * or * for every call";
pub const ACTION: &str = "Action";
pub const ADD: &str = "Add rule";

pub const THEME: &str = "Colour scheme";
pub const BRAND: &str = "Brand";
pub const COLOUR_THEME: &str = "Colour theme";

pub const GROUP_THEME: &str = "Theme";
pub const GROUP_LAYOUT: &str = "Layout";
pub const GROUP_CONVERSATION: &str = "Conversation";
pub const GROUP_TEXT: &str = "Text";
pub const GROUP_MOTION: &str = "Motion";

pub const TIMELINE: &str = "Timeline width";
pub const FOLLOW_UP: &str = "Follow-up";
pub const COLLAPSE_LONG: (&str, &str) = (
    "Collapse long messages",
    "Show the start of a long message, with a way to expand it",
);
pub const WRAP_CODE: (&str, &str) = (
    "Wrap code blocks",
    "Wrap long lines in code instead of scrolling sideways",
);
pub const SHOW_AGENT: (&str, &str) = ("Show agent", "Show the agent's name on each reply");

pub const UI_FONT: &str = "Interface font";
pub const UI_FONT_HINT: &str = "A font family name; leave empty for the theme's";
pub const CODE_FONT: &str = "Code font";
pub const CODE_FONT_HINT: &str = "A monospace family name; leave empty for the theme's";
pub const THEME_FONT: &str = "Theme font";
pub const FONT_SIZE: &str = "Font size";
pub const ZOOM: &str = "Zoom";
pub const REDUCE_MOTION: &str = "Reduce motion";

#[must_use]
pub const fn timeline(width: TimelineWidth) -> (&'static str, &'static str) {
    match width {
        TimelineWidth::Focused => ("Focused", "A narrow column, easiest for reading prose"),
        TimelineWidth::Comfortable => ("Comfortable", "Room for prose and code side by side"),
        TimelineWidth::Wide => ("Wide", "The widest column, for diffs and tables"),
    }
}

#[must_use]
pub const fn follow_up(follow: FollowUp) -> (&'static str, &'static str) {
    match follow {
        FollowUp::Queue => (
            "Queue",
            "A message sent during a run waits until the run ends",
        ),
        FollowUp::Steer => (
            "Steer",
            "A message sent during a run goes into the running turn",
        ),
    }
}

#[must_use]
pub const fn motion(pref: MotionPref) -> (&'static str, &'static str) {
    match pref {
        MotionPref::System => ("System", "Follow the system's setting"),
        MotionPref::On => ("On", "Keep animation to a minimum"),
        MotionPref::Off => ("Off", "Show every animation"),
    }
}

#[must_use]
pub const fn font_size(step: i8) -> (&'static str, &'static str) {
    match step {
        ..=-1 => ("Small", ""),
        0 => ("Default", ""),
        1 => ("Large", ""),
        2 => ("Larger", ""),
        _ => ("Largest", ""),
    }
}

#[must_use]
pub const fn zoom(percent: u16) -> (&'static str, &'static str) {
    match percent {
        ..=50 => ("50%", ""),
        51..=67 => ("67%", ""),
        68..=75 => ("75%", ""),
        76..=80 => ("80%", ""),
        81..=90 => ("90%", ""),
        91..=100 => ("100%", ""),
        101..=110 => ("110%", ""),
        111..=125 => ("125%", ""),
        126..=150 => ("150%", ""),
        151..=175 => ("175%", ""),
        _ => ("200%", ""),
    }
}

pub const PUSH: (&str, &str) = (
    "Push notifications",
    "Approvals waiting for you, replies and runs that finish",
);
pub const NO_PUSH: &str = "This device does not take notifications from the app.";

pub const SEARCH: &str = "Search shortcuts";
pub const SEARCH_HINT: &str = "Filter by action or key";
pub const NO_MATCH: &str = "No shortcut matches.";

pub const VERSION: &str = "Version";
pub const BUILD: &str = "Build";
pub const CORE: &str = "Core";
pub const COPY: &str = "Copy diagnostics";

#[must_use]
pub const fn section(section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Account => "Account and instance",
        SettingsSection::Models => "Models and providers",
        SettingsSection::Agents => "Agents and skills",
        SettingsSection::Servers => "MCP servers",
        SettingsSection::Permissions => "Permission rules",
        SettingsSection::Appearance => "Appearance",
        SettingsSection::Notifications => "Notifications",
        SettingsSection::Shortcuts => "Keyboard shortcuts",
        SettingsSection::Updates => "Updates",
        SettingsSection::About => "About",
    }
}

// Why: the one line under a page's title saying what the page holds.
#[must_use]
pub const fn about_section(section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Account => {
            "Who is signed in, to which instance, and the policy this window works under."
        },
        SettingsSection::Models => {
            "The models this instance offers you; the default starts every new session."
        },
        SettingsSection::Agents => {
            "The agent each session starts with, the subagents it can call and your skills."
        },
        SettingsSection::Servers => "The MCP servers this project starts and the tools they add.",
        SettingsSection::Permissions => {
            "What a tool may do without asking: each rule allows, asks or denies."
        },
        SettingsSection::Appearance => {
            "The colour scheme and theme, the conversation's layout, text and motion."
        },
        SettingsSection::Notifications => {
            "What reaches this device when the app is not in front of you."
        },
        SettingsSection::Shortcuts => "Every keyboard shortcut, found by action or by key.",
        SettingsSection::Updates => "The version running, its channel and how new versions arrive.",
        SettingsSection::About => "The version, the build and the core this app runs on.",
    }
}

// Why: a page's short name in the settings sidebar; its heading says it in
// full.
#[must_use]
pub const fn tab(section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Account => "Account",
        SettingsSection::Models => "Models",
        SettingsSection::Agents => "Agents",
        SettingsSection::Servers => "Servers",
        SettingsSection::Permissions => "Permissions",
        SettingsSection::Appearance => "Appearance",
        SettingsSection::Notifications => "Notifications",
        SettingsSection::Shortcuts => "Shortcuts",
        SettingsSection::Updates => "Updates",
        SettingsSection::About => "About",
    }
}

#[must_use]
pub const fn theme(choice: ThemeChoice) -> &'static str {
    match choice {
        ThemeChoice::System => "System",
        ThemeChoice::Light => "Light",
        ThemeChoice::Dark => "Dark",
    }
}

pub const PERMISSION_EMPTY: &str = "Name the tool the rule is for, such as bash or edit.";
pub const PERMISSION_SPACES: &str = "A permission is one word; remove the spaces, as in webfetch.";
pub const PATTERN_EMPTY: &str = "Say what the rule covers, or write * for every call.";

#[must_use]
pub fn duplicate(permission: &str, pattern: &str) -> String {
    format!(
        "A rule for {permission} {pattern} exists already; change its action in the list instead."
    )
}

pub const SERVERS: &str = "MCP servers";
pub const NO_SERVERS: &str = "No MCP servers are configured for this project.";
pub const DEFAULT_AGENT: &str = "Default agent";
pub const SUBAGENTS: &str = "Subagents";
pub const NO_AGENTS: &str = "No agents are available in this project.";
pub const SKILLS: &str = "Skills";
pub const NO_SKILLS: &str = "No skills are installed.";
pub const NO_DESCRIPTION: &str = "No description";

#[must_use]
pub const fn source_word(source: CatalogSource) -> &'static str {
    match source {
        CatalogSource::Instance => "Instance",
        CatalogSource::Project => "Project",
        CatalogSource::BuiltIn => "Built in",
    }
}

#[must_use]
pub fn server_state(state: &ServerState) -> String {
    match state {
        ServerState::Connecting => "Connecting".to_owned(),
        ServerState::Connected { tools: 1 } => "Connected, 1 tool".to_owned(),
        ServerState::Connected { tools } => format!("Connected, {tools} tools"),
        ServerState::Failed { .. } => "Could not start".to_owned(),
        ServerState::NeedsSignIn => "Needs sign-in".to_owned(),
        ServerState::Disabled => "Turned off".to_owned(),
    }
}

#[must_use]
pub fn listed(name: &str, source: CatalogSource, what: &str) -> String {
    format!("{name}, {}, {what}", source_word(source))
}

#[must_use]
pub fn model(name: &str, provider: &str) -> String {
    format!("{name}, {provider}")
}

pub const CMD_SWITCH: &str = "Switch instance";
pub const CMD_SIGN_OUT: &str = "Sign out of this instance";
pub const CMD_MODEL: &str = "Make the focused model the default";
pub const CMD_AGENT: &str = "Make the focused agent the default";
pub const CMD_ACTION: &str = "Set the new rule's action";
pub const CMD_ADD: &str = "Add the permission rule";
pub const CMD_REMOVE: &str = "Remove the focused rule";
pub const CMD_THEME: &str = "Change the colour scheme";
pub const CMD_BRAND: &str = "Change the brand";
pub const CMD_COPY: &str = "Copy diagnostics";
pub const CMD_RETRY: &str = "Reload settings";
pub const CMD_BACK: &str = "Back to the settings list";
pub const CMD_OPEN: &str = "Open settings";

// Why: a rule this window cannot remove says where it is set, which is
// why, and where it is changed instead.
#[must_use]
pub const fn managed(source: PolicySource) -> &'static str {
    match source {
        PolicySource::Instance | PolicySource::Organisation => {
            "Set by the instance's policy, so it cannot be removed here"
        },
        PolicySource::Project => "Set in the project's settings file; change it there",
        PolicySource::User => "Written as a list in your settings file; change it there",
        PolicySource::Default => "Built in, so it cannot be removed",
    }
}
