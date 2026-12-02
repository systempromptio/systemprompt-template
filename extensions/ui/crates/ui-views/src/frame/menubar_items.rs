//! How a row of the menu bar's table becomes items against the window's
//! state: its command's keys from the command table, whether it can act
//! now, its check mark, and the intent it sends; and the table itself, each
//! menu's rows in order.

use super::commands::{command, destination_key};
use super::menubar::{MenuBarItem, MenuBarState, MenuId};
use super::{Destination, FrameIntent, FrameOffers};
use crate::frame::nav_strings::NavWords;
use systemprompt_ui_components::locale::{Catalogue, Locale};

#[derive(Debug, Clone, Copy)]
pub(super) enum MenuRow {
    Cmd(&'static str, &'static str),
    Settings,
    Destinations,
    Sep,
}

const SETTINGS_ID: &str = "settings";
const OPEN_DESTINATION: &str = "OpenDestination";

enum Reach {
    Ready(FrameIntent),
    Waiting,
    Unknown,
}

fn reach(id: &str, state: &MenuBarState<'_>) -> Reach {
    if id == "CloseSession" {
        return state.open_tab.map_or(Reach::Waiting, |tab| {
            Reach::Ready(FrameIntent::CloseSession(tab.clone()))
        });
    }
    FrameIntent::from_command_id(id).map_or(Reach::Unknown, Reach::Ready)
}

// Why: what history and sign-in allow; a session command needs someone
// signed in, Back and Forward somewhere to go.
fn enabled(id: &str, state: &MenuBarState<'_>) -> bool {
    let h = state.history;
    match id {
        "GoBack" => h.back,
        "GoForward" => h.forward,
        "ReopenClosedSession" => h.reopen && state.signed_in,
        "NewSession" | "CloseSession" | "PrevSession" | "NextSession" | "SearchSessions"
        | "NextOpenSession" | "PrevOpenSession" => state.signed_in,
        _ => true,
    }
}

fn checked(id: &str, state: &MenuBarState<'_>) -> Option<bool> {
    match id {
        "ToggleSidebar" => Some(state.panels.sidebar),
        "ToggleInspector" => Some(state.panels.pane),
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

pub(super) fn resolve(
    row: MenuRow,
    state: &MenuBarState<'_>,
    offers: FrameOffers,
) -> Vec<Option<MenuBarItem>> {
    let lines: Vec<MenuBarItem> = match row {
        MenuRow::Sep => return vec![None],
        MenuRow::Cmd(id, label) => command_item(id, label, state, offers).into_iter().collect(),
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

// Why: on a Mac the application menu holds About, Check for updates and
// Settings beside the system's own Quit, Edit, Minimise and Maximise; Rune
// gives a host no edit command to send to a focused field elsewhere, so no
// platform gets an Edit menu from here.
pub(super) fn rows(menu: MenuId, mac: bool, locale: Locale) -> Vec<MenuRow> {
    use MenuRow::{Cmd, Destinations, Sep, Settings};
    match menu {
        MenuId::App if mac => vec![
            Cmd("About", NavWords::About.text(locale)),
            Cmd("CheckForUpdates", NavWords::CheckForUpdates.text(locale)),
            Sep,
            Settings,
            Sep,
            Cmd("ExportLogs", NavWords::ExportLogs.text(locale)),
        ],
        MenuId::App => Vec::new(),
        MenuId::File if mac => vec![
            Cmd("NewSession", NavWords::NewSession.text(locale)),
            Sep,
            Cmd("CloseSession", NavWords::CloseTab.text(locale)),
        ],
        MenuId::File => vec![
            Cmd("NewSession", NavWords::NewSession.text(locale)),
            Settings,
            Sep,
            Cmd("CloseSession", NavWords::CloseTab.text(locale)),
            Sep,
            Cmd("Quit", NavWords::Quit.text(locale)),
        ],
        MenuId::View => vec![
            Cmd("OpenPalette", NavWords::CommandPalette.text(locale)),
            Sep,
            Cmd("ToggleSidebar", NavWords::ToggleSidebar.text(locale)),
            Cmd("ToggleInspector", NavWords::TogglePane.text(locale)),
            Sep,
            Cmd("ZoomIn", NavWords::ZoomIn.text(locale)),
            Cmd("ZoomOut", NavWords::ZoomOut.text(locale)),
            Cmd("ZoomReset", NavWords::ActualSize.text(locale)),
            Sep,
            Cmd("ToggleFullscreen", NavWords::FullScreen.text(locale)),
        ],
        MenuId::Go => vec![
            Cmd("GoBack", NavWords::Back.text(locale)),
            Cmd("GoForward", NavWords::Forward.text(locale)),
            Sep,
            Cmd("PrevSession", NavWords::PreviousSession.text(locale)),
            Cmd("NextSession", NavWords::NextSession.text(locale)),
            Sep,
            Cmd("OpenHome", NavWords::Home.text(locale)),
            Cmd("SearchSessions", NavWords::SearchSessions.text(locale)),
            Cmd("OpenProjectSwitcher", NavWords::SwitchProject.text(locale)),
            Sep,
            Destinations,
        ],
        MenuId::Window => vec![
            Cmd("NextOpenSession", NavWords::NextTab.text(locale)),
            Cmd("PrevOpenSession", NavWords::PreviousTab.text(locale)),
            Sep,
            Cmd(
                "ReopenClosedSession",
                NavWords::ReopenClosedTab.text(locale),
            ),
        ],
        MenuId::Help if mac => Vec::new(),
        MenuId::Help => vec![
            Cmd("ExportLogs", NavWords::ExportLogs.text(locale)),
            Sep,
            Cmd("CheckForUpdates", NavWords::CheckForUpdates.text(locale)),
            Cmd("About", NavWords::About.text(locale)),
        ],
    }
}
