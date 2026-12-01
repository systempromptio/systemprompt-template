//! Every word the pickers show, so the view bodies hold none.

use systemprompt_screens::sidebar::DayBucket;

use super::PickerKind;

pub const RECENT: &str = "Recent";
pub const MESSAGES: &str = "Messages API";
pub const CHAT_COMPLETIONS: &str = "Chat Completions API";
pub const CONTEXT: &str = "Context window";
pub const OUTPUT: &str = "Longest reply";
pub const PROTOCOL: &str = "Protocol";
pub const READS: &str = "Reads";
pub const AGENTS: &str = "Agents";
pub const PROJECTS: &str = "Projects";
pub const FILES: &str = "Files";
pub const BUILT_IN: &str = "Built in";
pub const CUSTOM: &str = "This project";
pub const UNTITLED: &str = "Untitled session";
pub const RUNNING: &str = "Running now";
pub const CURRENT: &str = "Current";
pub const MODEL_TITLE: &str = "Select model";
pub const CLOSE: &str = "Close";
pub const FREE: &str = "Free";
pub const REASONING: &str = "Reasoning";
pub const VISION: &str = "Vision";
pub const OTHER: &str = "Other";
pub const DETAILS: &str = "Details";
pub const RETRY: &str = "Try again";
pub const OFFLINE: &str = "You are offline. The list loads when the connection returns.";
pub const POLICY_TITLE: &str = "Blocked by policy";
pub const NEXT_LOAD: &str = "Check the connection, then try again.";
pub const NEXT_POLICY: &str = "Ask an administrator for access.";
pub const LIST_FAILED: &str = "List unavailable";

// Why: a provider's display name: the known catalog ids by their brand,
// then the name the instance gives, then the id title-cased.
#[must_use]
pub fn provider(id: &str, name: Option<&str>) -> String {
    match id.to_ascii_lowercase().as_str() {
        "anthropic" => "Anthropic".to_owned(),
        "openai" => "OpenAI".to_owned(),
        "google" | "gemini" => "Google".to_owned(),
        _ => name.map_or_else(|| title_case(id), str::to_owned),
    }
}

fn title_case(id: &str) -> String {
    id.split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect::<String>())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
pub fn thousand(n: u32) -> String {
    format!("{n}k tokens")
}

#[must_use]
pub fn million(n: u32) -> String {
    format!("{n}M tokens")
}

#[must_use]
pub const fn reads(images: bool, reasoning: bool) -> &'static str {
    match (images, reasoning) {
        (true, true) => "Text and images, with reasoning",
        (true, false) => "Text and images",
        (false, true) => "Text, with reasoning",
        (false, false) => "Text",
    }
}

#[must_use]
pub const fn day(bucket: DayBucket) -> &'static str {
    match bucket {
        DayBucket::Today => "Today",
        DayBucket::Yesterday => "Yesterday",
        DayBucket::PreviousWeek => "Previous 7 days",
        DayBucket::PreviousMonth => "Previous 30 days",
        DayBucket::Older => "Older",
    }
}

// Why: the panel's name, the search field's placeholder, the loading
// label, and the empty list's title and next step, per picker.
#[must_use]
pub const fn name(kind: PickerKind) -> &'static str {
    match kind {
        PickerKind::Model => "Model picker",
        PickerKind::Mode => "Mode picker",
        PickerKind::Agent => "Agent picker",
        PickerKind::Project => "Project switcher",
        PickerKind::Session => "Session search",
        PickerKind::File => "File mention",
        PickerKind::Command => "Slash commands",
    }
}

#[must_use]
pub const fn placeholder(kind: PickerKind) -> &'static str {
    match kind {
        PickerKind::Model => "Search models",
        PickerKind::Mode => "Search modes",
        PickerKind::Agent => "Search agents",
        PickerKind::Project => "Search projects",
        PickerKind::Session => "Search sessions by title",
        PickerKind::File => "Search files in this project",
        PickerKind::Command => "Search commands",
    }
}

#[must_use]
pub const fn loading(kind: PickerKind) -> &'static str {
    match kind {
        PickerKind::Model => "Loading models",
        PickerKind::Mode => "Loading modes",
        PickerKind::Agent => "Loading agents",
        PickerKind::Project => "Loading projects",
        PickerKind::Session => "Loading sessions",
        PickerKind::File => "Loading files",
        PickerKind::Command => "Loading commands",
    }
}

#[must_use]
pub const fn empty(kind: PickerKind) -> (&'static str, &'static str) {
    match kind {
        PickerKind::Model => (
            "No models yet",
            "Add a provider in Settings, Models, then come back here.",
        ),
        PickerKind::Mode => (
            "No modes",
            "This instance offers one way of working; nothing to change.",
        ),
        PickerKind::Agent => (
            "No agents yet",
            "Add an agent in Settings, Agents, then come back here.",
        ),
        PickerKind::Project => (
            "No projects yet",
            "Open a folder with New session to add one.",
        ),
        PickerKind::Session => ("No sessions yet", "Start one with New session."),
        PickerKind::File => (
            "No files here",
            "Open a project folder to mention its files.",
        ),
        PickerKind::Command => (
            "No commands",
            "Add a command to the project to list it here.",
        ),
    }
}

#[must_use]
pub fn no_match(query: &str) -> String {
    format!("No match for \u{201c}{}\u{201d}", query.trim())
}
