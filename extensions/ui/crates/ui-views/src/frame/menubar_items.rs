//! How a row of the menu bar's table becomes items against the window's
//! state: its command's keys from the command table, whether it can act
//! now, its check mark, and the intent it sends.

use super::commands::{command, destination_key};
use super::menubar::{MenuBarItem, MenuBarState};
use super::{Destination, FrameIntent, FrameOffers, TabLayout};

/// One line of a menu's table before it is resolved against the state.
#[derive(Debug, Clone, Copy)]
pub(super) enum MenuRow {
    Cmd(&'static str, &'static str),
    Layout(TabLayout, &'static str),
    Settings,
    Destinations,
    Sep,
}

const SETTINGS_ID: &str = "settings";
const OPEN_DESTINATION: &str = "OpenDestination";
const SET_TAB_LAYOUT: &str = "SetTabLayout";

/// What a command can do now: send its intent, wait for a target (Close
/// tab with no tab open, listed but disabled), or nothing at all, as an id
/// this window has no intent for, which leaves its item out.
enum Reach {
    Ready(FrameIntent),
    Waiting,
    Unknown,
}

// Why: the commands a menu item sends with no target of its own. An id
// with no arm here, as one a later change adds to the table, is left out
// until its intent exists.
fn unit(id: &str) -> Option<FrameIntent> {
    Some(match id {
        "NewSession" => FrameIntent::NewSession,
        "OpenPalette" => FrameIntent::OpenPalette,
        "ToggleSidebar" => FrameIntent::ToggleSidebar,
        "ToggleInspector" => FrameIntent::ToggleInspector,
        "OpenHome" => FrameIntent::OpenHome,
        "OpenProjectSwitcher" => FrameIntent::OpenProjectSwitcher,
        "NextTab" => FrameIntent::NextTab,
        "PreviousTab" => FrameIntent::PreviousTab,
        "GoBack" => FrameIntent::GoBack,
        "GoForward" => FrameIntent::GoForward,
        "PrevSession" => FrameIntent::PrevSession,
        "NextSession" => FrameIntent::NextSession,
        "SearchSessions" => FrameIntent::SearchSessions,
        "ReopenClosedTab" => FrameIntent::ReopenClosedTab,
        "ToggleFullscreen" => FrameIntent::ToggleFullscreen,
        "About" => FrameIntent::About,
        "ExportLogs" => FrameIntent::ExportLogs,
        "Quit" => FrameIntent::Quit,
        "ZoomIn" => FrameIntent::ZoomIn,
        "ZoomOut" => FrameIntent::ZoomOut,
        "ZoomReset" => FrameIntent::ZoomReset,
        _ => return None,
    })
}

fn reach(id: &str, state: &MenuBarState<'_>) -> Reach {
    if id == "CloseTab" {
        return state.open_tab.map_or(Reach::Waiting, |tab| {
            Reach::Ready(FrameIntent::CloseTab(tab.clone()))
        });
    }
    unit(id).map_or(Reach::Unknown, Reach::Ready)
}

// Why: what history and sign-in allow; a session command needs someone
// signed in, Back and Forward somewhere to go.
fn enabled(id: &str, state: &MenuBarState<'_>) -> bool {
    let h = state.history;
    match id {
        "GoBack" => h.back,
        "GoForward" => h.forward,
        "ReopenClosedTab" => h.reopen && state.signed_in,
        "NewSession" | "CloseTab" | "PrevSession" | "NextSession" | "SearchSessions"
        | "NextTab" | "PreviousTab" => state.signed_in,
        _ => true,
    }
}

fn checked(id: &str, state: &MenuBarState<'_>) -> Option<bool> {
    match id {
        "ToggleSidebar" => Some(state.panels.sidebar),
        "ToggleInspector" => Some(state.panels.inspector),
        _ => None,
    }
}

fn command_item(
    id: &'static str,
    label: &str,
    state: &MenuBarState<'_>,
    offers: FrameOffers,
) -> Option<MenuBarItem> {
    let known = command(id)?;
    let (intent, ready) = match reach(id, state) {
        Reach::Ready(intent) if offers.admits(&intent) => (Some(intent), true),
        Reach::Ready(_) | Reach::Unknown => return None,
        Reach::Waiting => (None, false),
    };
    Some(MenuBarItem {
        id,
        key: format!("menu-{id}"),
        label: label.to_owned(),
        keybind: known.keybind,
        enabled: ready && enabled(id, state),
        checked: checked(id, state),
        intent,
    })
}

// Why: a destination the instance refuses is listed disabled, as the
// sidebar lists it (N11).
fn destination_item(d: &Destination) -> Option<MenuBarItem> {
    command(OPEN_DESTINATION)?;
    Some(MenuBarItem {
        id: OPEN_DESTINATION,
        key: format!("menu-{OPEN_DESTINATION}-{}", d.id),
        label: d.label.clone(),
        keybind: destination_key(&d.id),
        enabled: d.unavailable.is_none(),
        checked: None,
        intent: Some(FrameIntent::OpenDestination(d.id.clone())),
    })
}

// Why: the two tab layouts as a checked pair, each sending the layout
// it names.
fn layout_item(layout: TabLayout, label: &str, state: &MenuBarState<'_>) -> Option<MenuBarItem> {
    let known = command(SET_TAB_LAYOUT)?;
    let intent = FrameIntent::SetTabLayout(layout);
    let side = match layout {
        TabLayout::TopTabs => "top",
        TabLayout::SideTabs => "side",
    };
    Some(MenuBarItem {
        id: SET_TAB_LAYOUT,
        key: format!("menu-{SET_TAB_LAYOUT}-{side}"),
        label: label.to_owned(),
        keybind: known.keybind,
        enabled: true,
        checked: Some(state.tab_layout == layout),
        intent: Some(intent),
    })
}

/// The row's lines: `None` for a separator, each item it lists, nothing
/// for an item left out.
pub(super) fn resolve(
    row: MenuRow,
    state: &MenuBarState<'_>,
    offers: FrameOffers,
) -> Vec<Option<MenuBarItem>> {
    let lines: Vec<MenuBarItem> = match row {
        MenuRow::Sep => return vec![None],
        MenuRow::Cmd(id, label) => command_item(id, label, state, offers).into_iter().collect(),
        MenuRow::Layout(layout, label) => layout_item(layout, label, state).into_iter().collect(),
        MenuRow::Settings => state
            .destinations
            .iter()
            .filter(|d| d.id == SETTINGS_ID)
            .filter_map(destination_item)
            .collect(),
        MenuRow::Destinations => state
            .destinations
            .iter()
            .filter(|d| d.id != SETTINGS_ID)
            .filter_map(destination_item)
            .collect(),
    };
    lines.into_iter().map(Some).collect()
}
