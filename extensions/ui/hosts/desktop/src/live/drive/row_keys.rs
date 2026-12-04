//! The keys of the rows a destination draws, which the driven window
//! reports so a walk step can press the first of them by its stem.

use systemprompt_models::brain::FactStatus;
use systemprompt_ui_views::brain::{fact_key, proposal_key};
use systemprompt_ui_views::pickers::PickerList;

use super::super::LiveApp;
use super::part_list::{MENU_ITEMS, MENUS, PALETTE_ENTRIES};

// Why: the browser table's row key, as the kit's table view draws it.
pub(super) fn browser_row(id: &str) -> String {
    format!("browser-items-row-{id}")
}

// Why: a part the window reports again under a name a step can know (a row
// by its name, the first document) is scrolled to under its own key.
pub(crate) fn part_key(app: &LiveApp, part: &str) -> String {
    let rows = super::ui::browser_rows(app, chrono::Utc::now());
    let row = part.strip_prefix("entry-name-").map_or_else(
        || {
            if part == "document-first" {
                rows.iter().find(|i| i.kind.value() != "folder")
            } else {
                None
            }
        },
        |name| rows.iter().find(|i| i.name == name),
    );
    row.map_or_else(|| part.to_owned(), |i| browser_row(i.id.as_str()))
}

fn governance_keys(app: &LiveApp, keys: &mut Vec<String>) {
    let Some(read) = &app.governance.read else {
        return;
    };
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
    keys.extend(super::super::destinations::brain::part_keys(app));
    governance_keys(app, &mut keys);
    keys.extend(
        super::ui::browser_rows(app, chrono::Utc::now())
            .iter()
            .map(|i| browser_row(i.id.as_str())),
    );
    keys.extend(
        app.drive
            .section
            .uploads
            .iter()
            .map(|u| format!("browser-upload-{}", u.ticket.number())),
    );
    keys.extend(super::ui::part_keys(app));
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
