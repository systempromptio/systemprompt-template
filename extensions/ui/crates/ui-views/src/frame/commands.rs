//! The frame's command table: every [`FrameIntent`] with its keybinding,
//! its palette entry, or both. The command palette lists the table and the
//! intent-coverage gate reads its `chord(` and `palette(` lines, so there is
//! one place that says how each intent is reached without a pointer.

use super::{
    FrameIntent, FrameOffers, edit_strings as edits, nav_strings as nav, strings,
    update_strings as updates,
};
use systemprompt_screens::governance::Fix;
use systemprompt_ui_components::palette::PaletteEntry;
use systemprompt_ui_components::shortcut::{self, Platform};

pub(super) use super::chords::{chord_intent, work_chord};
pub(super) use super::destination_keys::destination_key;
use super::work::{self, WorkIntent};

/// One intent as the palette and the keyboard reach it. `keybind` is a
/// chord in the kit's neutral notation (`Mod+K`: Cmd on macOS, Ctrl elsewhere);
/// an intent that carries a value (a session, a fix) is bound to the key that
/// acts on the focused row or on the failure in view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameCommand {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub keybind: Option<&'static str>,
}

impl FrameCommand {
    // Why: the binding as the platform writes it (`⌘K` on macOS, `Ctrl+K`
    // elsewhere), for the palette's detail and the empty state's hint.
    #[must_use]
    pub fn keybind_label(&self) -> Option<String> {
        self.keybind
            .map(|spec| shortcut::format(spec, Platform::current()))
    }
}

// Why: each line names its intent as `FrameIntent::Variant` so the gate can
// read it, and the macro takes the variant's name as the command id, or the
// id in brackets after it where one variant carries several commands (the
// side toggles under `Work`); a test holds the ids to
// `FrameIntent::command_id` both ways.
macro_rules! commands {
    ($($kind:ident(FrameIntent::$variant:ident $([$id:ident])?, $label:expr, $group:expr $(, $key:expr)?)),* $(,)?) => {
        &[$(commands!(@entry $kind, [$variant $(, $id)?], $label, $group $(, $key)?)),*]
    };
    (@id [$variant:ident]) => {
        stringify!($variant)
    };
    (@id [$variant:ident, $id:ident]) => {
        stringify!($id)
    };
    (@entry chord, $ids:tt, $label:expr, $group:expr, $key:expr) => {
        FrameCommand { id: commands!(@id $ids), label: $label, group: $group, keybind: Some($key) }
    };
    (@entry palette, $ids:tt, $label:expr, $group:expr) => {
        FrameCommand { id: commands!(@id $ids), label: $label, group: $group, keybind: None }
    };
}

#[rustfmt::skip]
const COMMANDS: &[FrameCommand] = commands![
    chord(FrameIntent::OpenPalette, strings::CMD_PALETTE, strings::GROUP_GENERAL, "Mod+K"),
    chord(FrameIntent::NewSession, strings::NEW_SESSION, strings::GROUP_SESSIONS, "Mod+N"),
    chord(FrameIntent::Work[ToggleSidebar], strings::CMD_TOGGLE_SIDEBAR, strings::GROUP_VIEW, work::SIDEBAR_CHORD),
    chord(FrameIntent::OpenProjectSwitcher, strings::SWITCH_PROJECT, strings::GROUP_GENERAL, "Mod+O"),
    chord(FrameIntent::SelectSession, strings::CMD_OPEN_SESSION, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::ToggleExpanded, strings::CMD_TOGGLE_SUBTASKS, strings::GROUP_SESSIONS, "right"),
    palette(FrameIntent::OpenInstance, strings::CMD_INSTANCE, strings::GROUP_GENERAL),
    palette(FrameIntent::FixSync, strings::CMD_FIX_SYNC, strings::GROUP_GENERAL),
    palette(FrameIntent::ClearSearch, strings::CLEAR_SEARCH, strings::GROUP_SESSIONS),
    chord(FrameIntent::Work[ToggleInspector], work::strings::CMD_TOGGLE_PANE, strings::GROUP_VIEW, work::PANE_CHORD),
    palette(FrameIntent::OpenDestination, strings::CMD_OPEN_DESTINATION, strings::GROUP_GO),
    palette(FrameIntent::ShowStatus, strings::CMD_STATUS, strings::GROUP_GENERAL),
    palette(FrameIntent::RetrySessions, strings::RETRY_SESSIONS, strings::GROUP_SESSIONS),
    chord(FrameIntent::OpenHome, strings::CMD_HOME, strings::GROUP_GO, "Mod+Shift+H"),
    chord(FrameIntent::SelectTab, strings::CMD_SELECT_TAB, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::CloseTab, strings::CMD_CLOSE_TAB, strings::GROUP_SESSIONS, "Mod+W"),
    chord(FrameIntent::NextTab, strings::CMD_NEXT_TAB, strings::GROUP_SESSIONS, "Ctrl+Tab"),
    chord(FrameIntent::PreviousTab, strings::CMD_PREVIOUS_TAB, strings::GROUP_SESSIONS, "Ctrl+Shift+Tab"),
    palette(FrameIntent::SignOut, edits::CMD_SIGN_OUT, strings::GROUP_GENERAL),
    chord(FrameIntent::CloseOtherTabs, edits::CMD_CLOSE_OTHER_TABS, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::SessionAction, edits::CMD_SESSION_ACTION, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::ConfirmDelete, edits::CMD_CONFIRM_DELETE, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::CancelDelete, edits::CMD_CANCEL_DELETE, strings::GROUP_SESSIONS, "Escape"),
    chord(FrameIntent::OpenChange, edits::CMD_OPEN_CHANGE, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::CloseChange, edits::CMD_CLOSE_CHANGE, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::ExpandFold, edits::CMD_EXPAND_FOLD, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::ConfirmRevert, edits::CMD_CONFIRM_REVERT, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::CancelRevert, edits::CMD_CANCEL_REVERT, strings::GROUP_SESSIONS, "Escape"),
    chord(FrameIntent::Unrevert, edits::CMD_UNREVERT, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::ConfirmRename, edits::CMD_CONFIRM_RENAME, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::CancelRename, edits::CMD_CANCEL_RENAME, strings::GROUP_SESSIONS, "Escape"),
    chord(FrameIntent::GoBack, nav::CMD_GO_BACK, strings::GROUP_GO, "Mod+["),
    chord(FrameIntent::GoForward, nav::CMD_GO_FORWARD, strings::GROUP_GO, "Mod+]"),
    chord(FrameIntent::PrevSession, nav::CMD_PREVIOUS_SESSION, strings::GROUP_SESSIONS, "Alt+Up"),
    chord(FrameIntent::NextSession, nav::CMD_NEXT_SESSION, strings::GROUP_SESSIONS, "Alt+Down"),
    chord(FrameIntent::PrevUnseen, nav::CMD_PREVIOUS_UNSEEN, strings::GROUP_SESSIONS, "Alt+Shift+Up"),
    chord(FrameIntent::NextUnseen, nav::CMD_NEXT_UNSEEN, strings::GROUP_SESSIONS, "Alt+Shift+Down"),
    chord(FrameIntent::SearchSessions, nav::CMD_SEARCH_SESSIONS, strings::GROUP_SESSIONS, "Mod+Shift+F"),
    chord(FrameIntent::ReopenClosedTab, nav::CMD_REOPEN_TAB, strings::GROUP_SESSIONS, "Mod+Shift+T"),
    chord(FrameIntent::ToggleFullscreen, nav::CMD_FULL_SCREEN, strings::GROUP_VIEW, "F11"),
    palette(FrameIntent::About, nav::CMD_ABOUT, strings::GROUP_GENERAL),
    palette(FrameIntent::ExportLogs, nav::CMD_LOGS, strings::GROUP_GENERAL),
    palette(FrameIntent::Quit, nav::CMD_QUIT, strings::GROUP_GENERAL),
    chord(FrameIntent::ZoomIn, nav::CMD_ZOOM_IN, strings::GROUP_VIEW, "Mod+="),
    chord(FrameIntent::ZoomOut, nav::CMD_ZOOM_OUT, strings::GROUP_VIEW, "Mod+-"),
    chord(FrameIntent::ZoomReset, nav::CMD_ZOOM_RESET, strings::GROUP_VIEW, "Mod+0"),
    palette(FrameIntent::CheckForUpdates, updates::CMD_CHECK, updates::GROUP_UPDATES),
    palette(FrameIntent::UpdateDownload, updates::CMD_DOWNLOAD, updates::GROUP_UPDATES),
    palette(FrameIntent::UpdateCancel, updates::CMD_CANCEL, updates::GROUP_UPDATES),
    palette(FrameIntent::UpdateRestart, updates::CMD_RESTART, updates::GROUP_UPDATES),
    palette(FrameIntent::UpdateLater, updates::CMD_LATER, updates::GROUP_UPDATES),
    palette(FrameIntent::ShowReleaseNotes, updates::CMD_NOTES, updates::GROUP_UPDATES),
    chord(FrameIntent::SelectLayer, nav::CMD_SELECT_LAYER, strings::GROUP_VIEW, "enter"),
];

// Why: one table, in the order the palette lists it.
#[must_use]
pub const fn frame_commands() -> &'static [FrameCommand] {
    COMMANDS
}

pub(super) fn command(id: &str) -> Option<&'static FrameCommand> {
    COMMANDS.iter().find(|c| c.id == id)
}

// Why: the palette lists the commands that need no focused row (a
// session is opened or unfolded from the list, not from the palette) and
// whose control the host wires. A menu choice, a confirmation's answer and
// a diff's controls act where focus is; sign-out is listed by the host,
// which alone knows whether anyone is signed in, and so are the update's
// steps, which only its phase allows.
#[must_use]
pub fn palette_entries(offers: FrameOffers) -> Vec<PaletteEntry> {
    let left_out = |id: &str| {
        [
            FrameIntent::OpenProjectSwitcher,
            FrameIntent::OpenInstance,
            FrameIntent::Work(WorkIntent::TogglePane),
            FrameIntent::ShowStatus,
            FrameIntent::FixSync(Fix::SyncNow),
        ]
        .iter()
        .any(|i| i.command_id() == id && !offers.admits(i))
    };
    COMMANDS
        .iter()
        .filter(|c| {
            !matches!(
                c.id,
                "SelectSession"
                    | "ToggleExpanded"
                    | "OpenPalette"
                    | "OpenDestination"
                    | "SelectTab"
                    | "CloseTab"
                    | "SignOut"
                    | "CloseOtherTabs"
                    | "SessionAction"
                    | "ConfirmDelete"
                    | "CancelDelete"
                    | "OpenChange"
                    | "CloseChange"
                    | "ExpandFold"
                    | "ConfirmRevert"
                    | "CancelRevert"
                    | "Unrevert"
                    | "ConfirmRename"
                    | "CancelRename"
                    | "UpdateDownload"
                    | "UpdateCancel"
                    | "UpdateRestart"
                    | "UpdateLater"
            ) && !left_out(c.id)
        })
        .map(|c| {
            let entry = PaletteEntry::new(c.id, c.label, c.group);
            match c.keybind_label() {
                Some(label) => entry.keybind(label),
                None => entry,
            }
        })
        .collect()
}
