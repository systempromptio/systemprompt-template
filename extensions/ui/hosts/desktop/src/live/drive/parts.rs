//! What the driven window reports in `state.json`: the rectangle of each
//! part a walk presses or waits for, and the facts a step waits on (the
//! page, the open destination and Settings section, the overlays).

use std::collections::BTreeMap;

use systemprompt_models::brain::FactStatus;
use systemprompt_ui_views::brain::fact_key;
use systemprompt_ui_views::components::theme::rune::Cx;
use systemprompt_ui_views::drive::{EntryKind, PreviewThreads, entry_key};
use systemprompt_ui_views::pickers::PickerList;

use super::super::{LiveApp, OpenSession, Page};

// Why: the parts a walk presses or waits for, by the keys the views give
// them. A part that is not drawn is left out of the state.
const PARTS: &[&str] = &[
    "window",
    "frame",
    "titlebar",
    "app-menu",
    "app-menu-list-menu",
    "home",
    "tabs",
    "toggle-sidebar",
    "project-switcher",
    "open-palette",
    "toggle-inspector",
    "sidebar",
    "search-field",
    "new-session",
    "sessions-failed",
    "sidebar-foot",
    "destination-settings",
    "destinations",
    "instance",
    "account-menu",
    "account-settings",
    "account-switch",
    "account-sign-out",
    "home-page",
    "home-search",
    "home-projects",
    "home-sessions",
    "home-new-session",
    "add-project",
    "sync",
    "account",
    "session-header",
    "transcript",
    "reply-pending",
    "new-below",
    "empty-session",
    "composer",
    "composer-input",
    "model-chip",
    "send",
    "dock",
    "picker-panel",
    "picker-search",
    "palette-panel",
    "palette-search",
    "palette-empty",
    "inspector",
    "inspector-close",
    "details",
    "settings-title",
    "settings-sections",
    "settings-heading",
    "models",
    "rules",
    "rules-list",
    "appearance",
    "scheme-0",
    "scheme-1",
    "scheme-2",
    "shortcut-sheet",
    "about",
    "inbox",
    "inbox-button",
    "inbox-count",
    "fact-header",
    "thread-reply",
    "always-confirm",
    "rule-editor",
    "rule-permission",
    "rule-pattern",
    "rule-add",
    "preview-title",
    "inbox-heading",
    "inbox-body",
    "inbox-failed",
    "mark-all",
    "brain",
    "brain-title",
    "brain-search",
    "brain-filters",
    "brain-facts",
    "brain-queue",
    "governance-detail",
    "governance-line",
    "drive",
    "drive-title",
    "drive-search",
    "drive-tree",
    "drive-sync",
    "drive-sync-folder",
    "sync-folder-line",
    "drive-preview-heading",
    "preview-body",
    "signin",
    "signin-column",
];

const SECTIONS: [&str; 8] = [
    "account", "models", "agents", "servers", "permissions", "appearance", "shortcuts", "about",
];

// Why: the palette entries a walk runs, by the ids the palette lists them
// under.
const PALETTE_ENTRIES: [&str; 5] = ["NewSession", "ToggleInspector", "OpenProjectSwitcher", "OpenHome", "SignOut"];

// Why: the keys of the rows a destination draws from what the window
// holds, so a step can press the first of them by its stem.
fn row_keys(app: &LiveApp) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    if let Some(inbox) = &app.notices.inbox {
        keys.extend(inbox.items().iter().map(|n| format!("notice-{}", n.id.as_str())));
    }
    keys.extend(FactStatus::ALL.iter().map(|s| format!("filter-{}", s.as_str())));
    if let Some(facts) = app.brain.listing.facts.ready() {
        keys.extend(facts.iter().map(|f| fact_key(f.id.as_str())));
    }
    if let Some(read) = &app.governance.read {
        for (layer, (_, rules)) in read.layers.iter().enumerate() {
            keys.extend((0..rules.len()).map(|index| format!("rule-{layer}.{index}")));
        }
        if let Some(session) = &app.governance.session {
            keys.extend(
                read.decisions
                    .iter()
                    .filter(|d| &d.session == session)
                    .map(|d| format!("decision-{}", d.call.as_str())),
            );
        }
    }
    keys.extend(app.drive.page.entries.iter().map(|e| entry_key(e.id.as_str())));
    if let Some(PreviewThreads::Ready(threads)) = app.drive.page.preview.as_ref().map(|p| &p.threads) {
        for thread in threads {
            let id = thread.id.as_str();
            keys.extend([format!("thread-reply-{id}"), format!("thread-resolve-{id}"), format!("reply-send-{id}")]);
        }
    }
    keys.extend(PALETTE_ENTRIES.iter().map(|id| format!("palette-option-{id}")));
    if let PickerList::Ready(items) = app.project_list() {
        keys.extend(items.iter().map(|item| format!("picker-option-{}", item.id)));
    }
    keys
}

#[must_use]
pub fn unavailable(app: &LiveApp) -> Vec<String> {
    let mut off: Vec<String> = app.destinations()
        .into_iter()
        .filter(|d| d.unavailable.is_some())
        .map(|d| d.id)
        .collect();
    off.sort();
    off.dedup();
    off
}

// Why: a destination drawn disabled is reported twice: as its own part and
// as `unavailable-<id>`, which a segment waits on to capture the reason
// and pass instead of pressing a control that takes no press; the newest
// tab is reported again as `tab-last`.
pub fn drive_rects(app: &LiveApp, cx: &Cx<LiveApp>, off: &[String]) -> BTreeMap<String, [f32; 4]> {
    let mut rects: BTreeMap<String, [f32; 4]> = BTreeMap::new();
    let mut read = |key: String| {
        if let Some(rect) = cx.layout(&key) {
            rects.insert(key, rect);
        }
    };
    for part in PARTS {
        read((*part).to_owned());
    }
    for section in SECTIONS {
        read(format!("section-{section}"));
    }
    for destination in app.destinations() {
        read(format!("destination-{}", destination.id));
    }
    let mut docked: Vec<&String> = app.docked.iter().collect();
    docked.sort();
    for call in docked {
        read(format!("approve-{call}"));
        read(format!("approval-always-{call}"));
        read(format!("approve-always-{call}"));
        read(format!("deny-{call}"));
    }
    for tab in &app.tabs {
        read(format!("tab-{}", tab.as_str()));
        read(format!("tab-close-{}", tab.as_str()));
    }
    for model in &app.models {
        read(format!("picker-option-{}", model.id));
    }
    for key in row_keys(app) {
        read(key);
    }
    for id in off {
        if let Some(rect) = rects.get(&format!("destination-{id}")).copied() {
            rects.insert(format!("unavailable-{id}"), rect);
        }
    }
    // Why: a tree's first row is a folder wherever there is one, so the
    // first document is reported again under a name a step can press.
    let document = app
        .drive
        .page
        .entries
        .iter()
        .find(|e| e.kind != EntryKind::Folder)
        .and_then(|e| rects.get(&entry_key(e.id.as_str())).copied());
    if let Some(rect) = document {
        rects.insert("document-first".to_owned(), rect);
    }
    // Why: a row's key is its id, which a step cannot know; the row is
    // reported again under its name.
    for entry in &app.drive.page.entries {
        if let Some(rect) = rects.get(&entry_key(entry.id.as_str())).copied() {
            rects.insert(format!("entry-name-{}", entry.name), rect);
        }
    }
    // Why: the strip keeps tabs in the order they were opened, so the last
    // is the session the latest segment worked in.
    let last = app.tabs.last().and_then(|tab| rects.get(&format!("tab-{}", tab.as_str())).copied());
    if let Some(rect) = last {
        rects.insert("tab-last".to_owned(), rect);
    }
    rects
}

// Why: the facts a step waits on beside the parts.
// JSON: the state file is read by key from the walk's script, which has no
// Rust type to share.
#[must_use]
pub fn drive_facts(app: &LiveApp, off: &[String], rects: &BTreeMap<String, [f32; 4]>) -> serde_json::Value {
    let mut docked: Vec<&String> = app.docked.iter().collect();
    docked.sort();
    let destination = if let Page::Destination(id) = &app.page { Some(id.as_str()) } else { None };
    serde_json::json!({
        "rects": rects,
        "busy": app.open.as_ref().is_some_and(OpenSession::is_busy),
        "open": app.open.is_some(),
        "page": format!("{:?}", app.page),
        "destination": destination,
        "section": app.settings.section.map(|s| s.id()),
        "theme": format!("{:?}", app.settings.theme),
        "tabs": app.tabs.iter().map(|id| id.as_str()).collect::<Vec<_>>(),
        "gate": app.gate.is_some(),
        "picker": app.picker.kind().is_some(),
        "overlay": app.picker.kind().map(|kind| format!("{kind:?}")),
        "palette": app.palette.is_open(),
        "inspector": app.inspector,
        "account_menu": app.account_menu,
        "unavailable": off,
        "docked": docked,
        "model": app.model_name(),
    })
}

#[cfg(test)]
mod tests {
    use systemprompt_device::view::AccountStatus;
    use systemprompt_ui_views::settings::SettingsSection;

    use super::super::super::Event;
    use super::super::super::tests::{account, signed_in};
    use super::*;

    #[test]
    fn a_destination_the_instance_does_not_admit_is_reported_unavailable() {
        let mut app = signed_in();
        assert!(unavailable(&app).is_empty());
        app.on(Event::Enabled(Some(vec!["drive".to_owned()])));
        assert_eq!(unavailable(&app), ["brain", "governance", "notifications"]);
        app.on(Event::Accounts(account(AccountStatus::SignedOut)));
        assert!(unavailable(&app).is_empty());
    }

    #[test]
    fn the_facts_name_the_open_destination_and_section() {
        let mut app = signed_in();
        let facts = drive_facts(&app, &[], &BTreeMap::new());
        assert!(facts["destination"].is_null());
        assert_eq!(facts["palette"], false);
        app.open_settings(Some(SettingsSection::Appearance));
        let facts = drive_facts(&app, &["brain".to_owned()], &BTreeMap::new());
        assert_eq!(facts["destination"], "settings");
        assert_eq!(facts["section"], "appearance");
        assert_eq!(facts["unavailable"], serde_json::json!(["brain"]));
    }

    #[test]
    fn the_rows_of_a_destination_are_keyed_as_the_views_key_them() {
        let app = signed_in();
        let keys = row_keys(&app);
        assert!(keys.iter().any(|k| k == "filter-candidate"));
        assert!(keys.iter().any(|k| k == "palette-option-NewSession"));
    }
}
