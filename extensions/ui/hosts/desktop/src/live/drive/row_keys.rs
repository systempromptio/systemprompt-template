//! The keys of the rows a destination draws, which the driven window
//! reports so a walk step can press the first of them by its stem.

use systemprompt_models::brain::FactStatus;
use systemprompt_ui_views::brain::{fact_key, proposal_key};
use systemprompt_ui_views::drive::{PreviewThreads, entry_key};
use systemprompt_ui_views::pickers::PickerList;

use super::super::LiveApp;
use super::part_list::{MENU_ITEMS, MENUS, PALETTE_ENTRIES};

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
