//! What the driven window reports in `state.json`: the rectangle of each
//! part a walk presses or waits for, and the facts a step waits on (the
//! page, the open destination and Settings section, the overlays, the
//! menus, the zoom and the history).

use std::collections::BTreeMap;

use systemprompt_models::brain::FactStatus;
use systemprompt_ui_views::brain::{fact_key, proposal_key};
use systemprompt_ui_views::components::theme::rune::Cx;
use systemprompt_ui_views::drive::{EntryKind, PreviewThreads, entry_key};
use systemprompt_ui_views::frame::{PANE_DETAILS, PANE_LAYER};
use systemprompt_ui_views::pickers::PickerList;

use super::super::{LiveApp, OpenSession, Page, work};
use super::part_list::{MENU_ITEMS, MENUS, PALETTE_ENTRIES, PARTS, SECTIONS};

// Why: the keys of the rows a destination draws from what the window
// holds, so a step can press the first of them by its stem.
pub(crate) fn row_keys(app: &LiveApp) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    if let Some(inbox) = &app.notices.inbox {
        keys.extend(
            inbox
                .items()
                .iter()
                .map(|n| format!("notice-{}", n.id.as_str())),
        );
    }
    keys.extend(
        FactStatus::ALL
            .iter()
            .map(|s| format!("filter-{}", s.as_str())),
    );
    if let Some(facts) = app.brain.listing.facts.ready() {
        keys.extend(facts.iter().map(|f| fact_key(f.id.as_str())));
    }
    if let Some(proposals) = app.brain.inbox.proposals.ready() {
        keys.extend(proposals.iter().map(|p| proposal_key(p.id.as_str())));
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
    keys.extend(
        app.drive
            .page
            .entries
            .iter()
            .map(|e| entry_key(e.id.as_str())),
    );
    if let Some(PreviewThreads::Ready(threads)) =
        app.drive.page.preview.as_ref().map(|p| &p.threads)
    {
        for thread in threads {
            let id = thread.id.as_str();
            keys.extend([
                format!("thread-reply-{id}"),
                format!("thread-resolve-{id}"),
                format!("reply-send-{id}"),
            ]);
        }
    }
    keys.extend(
        PALETTE_ENTRIES
            .iter()
            .map(|id| format!("palette-option-{id}")),
    );
    if let PickerList::Ready(items) = app.project_list() {
        keys.extend(
            items
                .iter()
                .map(|item| format!("picker-option-{}", item.id)),
        );
    }
    // Why: the session search lists the sessions as the sidebar does, each
    // keyed by its session id.
    if let PickerList::Ready(items) = app.session_list() {
        keys.extend(
            items
                .iter()
                .map(|item| format!("picker-option-{}", item.id)),
        );
    }
    for menu in MENUS {
        keys.push(format!("menubar-{menu}"));
        keys.push(format!("menubar-{menu}-sub-menu"));
    }
    keys.extend(MENU_ITEMS.iter().map(|item| (*item).to_owned()));
    keys
}

#[must_use]
pub fn unavailable(app: &LiveApp) -> Vec<String> {
    let mut off: Vec<String> = app
        .destinations()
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
// open session is reported again as `tab-last`.
pub fn drive_rects(app: &LiveApp, cx: &Cx<LiveApp>, off: &[String]) -> BTreeMap<String, [f32; 4]> {
    let mut rects: BTreeMap<String, [f32; 4]> = BTreeMap::new();
    // Why: a section is the header's layer tab at Regular and Wide and a
    // row of the in-page list at Compact; whichever is drawn is reported
    // under the section's own name.
    for section in SECTIONS {
        let name = format!("section-{section}");
        let rect = cx
            .layout(&format!("layer-settings.{section}"))
            .or_else(|| cx.window_layout(&name));
        if let Some(rect) = rect {
            rects.insert(name, rect);
        }
    }
    // Why: where a part shows now, after every scroll above it; the laid-out
    // rect stays where the list was at the top, so the walk pressed rows
    // that had scrolled away and never saw a scrolled one come into view.
    let mut read = |key: String| {
        if let Some(rect) = cx.window_layout(&key) {
            rects.insert(key, rect);
        }
    };
    for part in PARTS {
        read((*part).to_owned());
    }
    // Why: the pane's layer tabs in the header's trail zone, one per
    // destination and Details, keyed as the header draws them.
    for destination in app.destinations() {
        read(format!("destination-{}", destination.id));
        read(format!("layer-{PANE_LAYER}{}", destination.id));
    }
    read(format!("layer-{PANE_DETAILS}"));
    // Why: the calls the docks hold, as the transcript is told them.
    for call in &app.transcript.held {
        for stem in [
            "approve",
            "approval-always",
            "approve-always",
            "deny",
            "dock-reason",
            "deny-reason",
            "dock-held",
        ] {
            read(format!("{stem}-{call}"));
        }
    }
    for tab in &app.tabs {
        read(format!("open-{}", tab.as_str()));
    }
    // Why: a proposal's buttons carry its id, which a step presses by stem.
    for held in app.work.proposals.values() {
        for card in &held.cards {
            read(format!("proposal-accept-{}", card.id));
            read(format!("proposal-reject-{}", card.id));
        }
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
    // Why: the sidebar lists the open sessions in the order they were
    // opened, so the last is the session the latest segment worked in.
    let last = app
        .tabs
        .last()
        .and_then(|tab| rects.get(&format!("open-{}", tab.as_str())).copied());
    if let Some(rect) = last {
        rects.insert("tab-last".to_owned(), rect);
    }
    rects
}

// Why: the facts a step waits on beside the parts.
// JSON: the state file is read by key from the walk's script, which has no
// Rust type to share.
#[must_use]
pub fn drive_facts(
    app: &LiveApp,
    off: &[String],
    rects: &BTreeMap<String, [f32; 4]>,
) -> serde_json::Value {
    let docked = &app.transcript.held;
    let destination = match &app.page {
        Page::Destination(id) => Some(id.as_str()),
        Page::Home | Page::Session => work::shown_destination(app).map(work::id_of),
    };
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
        "pane": app.work.side.open,
        "sidebar": app.work.sidebar.open,
        "account_menu": app.account_menu,
        "app_menu": app.app_menu,
        "menubar": app.menubar,
        "zoom": app.look().zoom,
        "behind": app.history.behind(),
        "ahead": app.history.ahead(),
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
