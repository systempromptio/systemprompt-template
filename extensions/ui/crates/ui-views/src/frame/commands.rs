//! The frame's command table: every [`FrameIntent`] with its keybinding,
//! its palette entry, or both. The command palette lists the table and the
//! intent-coverage gate reads its `chord(` and `palette(` lines, so there is
//! one place that says how each intent is reached without a pointer.

use systemprompt_ui_components::palette::PaletteEntry;
use systemprompt_ui_components::shortcut::{self, Platform};
use systemprompt_ui_components::theme::rune::{Chord, KeyEvent};

use super::{Dispatch, FrameIntent, FrameOffers, edit_strings as edits, strings};
use systemprompt_screens::governance::Fix;
use systemprompt_screens::store::SessionId;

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
// read it, and the macro takes the variant's name as the command id; a test
// holds the ids to `FrameIntent::command_id` both ways.
macro_rules! commands {
    ($($kind:ident(FrameIntent::$variant:ident, $label:expr, $group:expr $(, $key:expr)?)),* $(,)?) => {
        &[$(commands!(@entry $kind, $variant, $label, $group $(, $key)?)),*]
    };
    (@entry chord, $variant:ident, $label:expr, $group:expr, $key:expr) => {
        FrameCommand { id: stringify!($variant), label: $label, group: $group, keybind: Some($key) }
    };
    (@entry palette, $variant:ident, $label:expr, $group:expr) => {
        FrameCommand { id: stringify!($variant), label: $label, group: $group, keybind: None }
    };
}

#[rustfmt::skip]
const COMMANDS: &[FrameCommand] = commands![
    chord(FrameIntent::OpenPalette, strings::CMD_PALETTE, strings::GROUP_GENERAL, "Mod+K"),
    chord(FrameIntent::NewSession, strings::NEW_SESSION, strings::GROUP_SESSIONS, "Mod+N"),
    chord(FrameIntent::ToggleSidebar, strings::CMD_TOGGLE_SIDEBAR, strings::GROUP_VIEW, "Mod+B"),
    chord(FrameIntent::OpenProjectSwitcher, strings::SWITCH_PROJECT, strings::GROUP_GENERAL, "Mod+O"),
    chord(FrameIntent::SelectSession, strings::CMD_OPEN_SESSION, strings::GROUP_SESSIONS, "enter"),
    chord(FrameIntent::ToggleExpanded, strings::CMD_TOGGLE_SUBTASKS, strings::GROUP_SESSIONS, "right"),
    palette(FrameIntent::OpenInstance, strings::CMD_INSTANCE, strings::GROUP_GENERAL),
    palette(FrameIntent::FixSync, strings::CMD_FIX_SYNC, strings::GROUP_GENERAL),
    palette(FrameIntent::ClearSearch, strings::CLEAR_SEARCH, strings::GROUP_SESSIONS),
    chord(FrameIntent::ToggleInspector, strings::CMD_INSPECTOR, strings::GROUP_VIEW, "Mod+I"),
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
];

// Why: the inbox's page id, which the tab strip's inbox button opens.
pub(super) const INBOX_ID: &str = "notifications";

/// A destination's own key: the destination's id as the host names its
/// page, the words the shortcuts sheet lists it under, and the chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestinationKey {
    pub id: &'static str,
    pub label: &'static str,
    pub keybind: &'static str,
}

// Why: every optional destination has a key of its own, chosen against the
// whole key table. The window previews these before any row, so
// Mod+Shift+A would take the dock's Always allow from it, and Mod+Shift+G
// is the pickers'; Governance takes L. A destination the instance refuses keeps its key, which then
// does nothing, as its row takes no press.
const DESTINATION_KEYS: &[DestinationKey] = &[
    DestinationKey {
        id: INBOX_ID,
        label: strings::CMD_GO_INBOX,
        keybind: "Mod+Shift+I",
    },
    DestinationKey {
        id: "drive",
        label: strings::CMD_GO_DRIVE,
        keybind: "Mod+Shift+D",
    },
    DestinationKey {
        id: "brain",
        label: strings::CMD_GO_BRAIN,
        keybind: "Mod+Shift+B",
    },
    DestinationKey {
        id: "governance",
        label: strings::CMD_GO_GOVERNANCE,
        keybind: "Mod+Shift+L",
    },
    DestinationKey {
        id: "settings",
        label: strings::CMD_GO_SETTINGS,
        keybind: "Mod+,",
    },
];

// Why: the destinations' keys, for the shortcuts sheet.
#[must_use]
pub const fn destination_keys() -> &'static [DestinationKey] {
    DESTINATION_KEYS
}

pub(super) fn destination_key(id: &str) -> Option<&'static str> {
    DESTINATION_KEYS
        .iter()
        .find(|d| d.id == id)
        .map(|d| d.keybind)
}

// Why: one palette entry per destination listed, in its order, with the
// destination's key where it has one; one the instance refuses is listed
// with its reason and takes no choice (N11). The entry id is
// `OpenDestination:<id>`.
#[must_use]
pub fn destination_entries(destinations: &[super::Destination]) -> Vec<PaletteEntry> {
    destinations
        .iter()
        .map(|d| {
            let mut entry = PaletteEntry::new(
                format!("OpenDestination:{}", d.id),
                d.label.clone(),
                strings::GROUP_GO,
            );
            if let Some(spec) = destination_key(&d.id) {
                entry = entry.keybind(shortcut::format(spec, Platform::current()));
            }
            match &d.unavailable {
                Some(why) => entry.unavailable(why.clone()),
                None => entry,
            }
        })
        .collect()
}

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
// which alone knows whether anyone is signed in.
#[must_use]
pub fn palette_entries(offers: FrameOffers) -> Vec<PaletteEntry> {
    let left_out = |id: &str| {
        [
            FrameIntent::OpenProjectSwitcher,
            FrameIntent::OpenInstance,
            FrameIntent::ToggleInspector,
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

// Why: the frame intent a window-wide chord asks for, if `ev` is one.
// `tab` is the open tab, which the close chord acts on; with none it does
// nothing.
pub(super) fn chord_intent(
    ev: &KeyEvent,
    offers: FrameOffers,
    tab: Option<&SessionId>,
) -> Option<FrameIntent> {
    let global = [
        FrameIntent::OpenPalette,
        FrameIntent::NewSession,
        FrameIntent::ToggleSidebar,
        FrameIntent::OpenProjectSwitcher,
        FrameIntent::ToggleInspector,
        FrameIntent::OpenHome,
        FrameIntent::PreviousTab,
        FrameIntent::NextTab,
    ];
    let matches = |spec: &str| Chord::parse(spec).is_ok_and(|chord| chord.matches(ev));
    let close = command("CloseTab").and_then(|c| c.keybind);
    if let Some(id) = tab
        && close.is_some_and(matches)
    {
        return Some(FrameIntent::CloseTab(id.clone()));
    }
    global
        .into_iter()
        .filter(|intent| offers.admits(intent))
        .find(|intent| {
            command(intent.command_id())
                .and_then(|c| c.keybind)
                .is_some_and(matches)
        })
        .or_else(|| {
            DESTINATION_KEYS
                .iter()
                .find(|d| matches(d.keybind))
                .map(|d| FrameIntent::OpenDestination(d.id.to_owned()))
        })
}

// Why: the window-wide chords. The frame's root previews them, so they act
// from inside a text field too, and a host passes this to its window
// `on_key` for keys that arrive with nothing focused, so both reach the
// same table.
pub fn frame_key<S>(state: &mut S, ev: &KeyEvent, offers: FrameOffers, send: Dispatch<S>) -> bool {
    frame_key_with(state, ev, offers, None, send)
}

// Why: as [`frame_key`], for a window with tabs: `tab` is the open tab, so
// the close chord reaches it with nothing focused.
pub fn frame_key_with<S>(
    state: &mut S,
    ev: &KeyEvent,
    offers: FrameOffers,
    tab: Option<&SessionId>,
    send: Dispatch<S>,
) -> bool {
    chord_intent(ev, offers, tab).is_some_and(|intent| {
        send(state, intent);
        true
    })
}

// Why: the open page's own chords, from its binding table. Only an intent
// that needs no row is reached here; a row's keys are its own to take.
pub fn page_key<S, I: Clone>(
    state: &mut S,
    ev: &KeyEvent,
    table: &[crate::transcript::Binding<I>],
    send: fn(&mut S, I),
) -> bool {
    let intent = table.iter().find_map(|binding| match binding.reach {
        crate::transcript::Reach::Chord(spec)
            if Chord::parse(spec).is_ok_and(|chord| chord.matches(ev)) =>
        {
            binding.intent(None)
        },
        crate::transcript::Reach::Chord(_) | crate::transcript::Reach::Palette(_) => None,
    });
    intent.is_some_and(|intent| {
        send(state, intent);
        true
    })
}
