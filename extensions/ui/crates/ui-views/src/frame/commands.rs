//! The frame's command table: every [`FrameIntent`] with its keybinding,
//! its palette entry, or both. The command palette lists the table and the
//! intent-coverage gate reads its `chord(` and `palette(` lines, so there is
//! one place that says how each intent is reached without a pointer.

use super::edit_strings::{self as edits, EditWords as EW};
use super::nav_strings::{self as nav, NavWords as NW};
use super::strings::{self, FrameWords as FW};
use super::update_strings::{self as updates, UpdateWords as UW};
use super::work::strings::{self as work_words, WorkWords};
use super::{FrameIntent, FrameOffers};
use systemprompt_screens::governance::Fix;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::palette::PaletteEntry;
use systemprompt_ui_components::shortcut::{self, Platform};

pub(super) use super::chords::{chord_intent, work_chord};
pub(super) use super::destination_keys::destination_key;
use super::work::{self, WorkIntent};

/// A command's name, from whichever of the frame's tables holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Said {
    Frame(FW),
    Edit(EW),
    Nav(NW),
    Update(UW),
    Work(WorkWords),
}

impl Said {
    pub(crate) const fn english(self) -> &'static str {
        match self {
            Self::Frame(key) => strings::english(key),
            Self::Edit(key) => edits::english(key),
            Self::Nav(key) => nav::english(key),
            Self::Update(key) => updates::english(key),
            Self::Work(key) => work_words::english(key),
        }
    }

    pub(crate) fn text(self, locale: Locale) -> &'static str {
        match self {
            Self::Frame(key) => key.text(locale),
            Self::Edit(key) => key.text(locale),
            Self::Nav(key) => key.text(locale),
            Self::Update(key) => key.text(locale),
            Self::Work(key) => key.text(locale),
        }
    }
}

/// One intent as the palette and the keyboard reach it.
///
/// `keybind` is a chord in the kit's neutral notation (`Mod+K`: Cmd on macOS,
/// Ctrl elsewhere); an intent that carries a value (a session, a fix) is bound
/// to the key that acts on the focused row or on the failure in view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameCommand {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub keybind: Option<&'static str>,
    pub(crate) said: [Said; 2],
}

impl FrameCommand {
    // Why: `label` and `group` are the English words; these are the
    // person's.
    #[must_use]
    pub fn label_in(&self, locale: Locale) -> &'static str {
        self.said[0].text(locale)
    }

    #[must_use]
    pub fn group_in(&self, locale: Locale) -> &'static str {
        self.said[1].text(locale)
    }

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
        FrameCommand { id: commands!(@id $ids), label: $label.english(), group: $group.english(), keybind: Some($key), said: [$label, $group] }
    };
    (@entry palette, $ids:tt, $label:expr, $group:expr) => {
        FrameCommand { id: commands!(@id $ids), label: $label.english(), group: $group.english(), keybind: None, said: [$label, $group] }
    };
}

#[rustfmt::skip]
const COMMANDS: &[FrameCommand] = commands![
    chord(FrameIntent::OpenPalette, Said::Frame(FW::CmdPalette), Said::Frame(FW::GroupGeneral), "Mod+K"),
    chord(FrameIntent::NewSession, Said::Frame(FW::NewSession), Said::Frame(FW::GroupSessions), "Mod+N"),
    chord(FrameIntent::Work[ToggleSidebar], Said::Frame(FW::CmdToggleSidebar), Said::Frame(FW::GroupView), work::SIDEBAR_CHORD),
    chord(FrameIntent::OpenProjectSwitcher, Said::Frame(FW::SwitchProject), Said::Frame(FW::GroupGeneral), "Mod+O"),
    chord(FrameIntent::SelectSession, Said::Frame(FW::CmdOpenSession), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::ToggleExpanded, Said::Frame(FW::CmdToggleSubtasks), Said::Frame(FW::GroupSessions), "right"),
    palette(FrameIntent::OpenInstance, Said::Frame(FW::CmdInstance), Said::Frame(FW::GroupGeneral)),
    palette(FrameIntent::FixSync, Said::Frame(FW::CmdFixSync), Said::Frame(FW::GroupGeneral)),
    palette(FrameIntent::ClearSearch, Said::Frame(FW::ClearSearch), Said::Frame(FW::GroupSessions)),
    chord(FrameIntent::Work[ToggleInspector], Said::Work(WorkWords::CmdTogglePane), Said::Frame(FW::GroupView), work::PANE_CHORD),
    palette(FrameIntent::OpenDestination, Said::Frame(FW::CmdOpenDestination), Said::Frame(FW::GroupGo)),
    palette(FrameIntent::ShowStatus, Said::Frame(FW::CmdStatus), Said::Frame(FW::GroupGeneral)),
    palette(FrameIntent::RetrySessions, Said::Frame(FW::RetrySessions), Said::Frame(FW::GroupSessions)),
    chord(FrameIntent::OpenHome, Said::Frame(FW::CmdHome), Said::Frame(FW::GroupGo), "Mod+Shift+H"),
    chord(FrameIntent::CloseSession, Said::Frame(FW::CmdCloseTab), Said::Frame(FW::GroupSessions), "Mod+W"),
    chord(FrameIntent::NextOpenSession, Said::Frame(FW::CmdNextTab), Said::Frame(FW::GroupSessions), "Ctrl+Tab"),
    chord(FrameIntent::PrevOpenSession, Said::Frame(FW::CmdPreviousTab), Said::Frame(FW::GroupSessions), "Ctrl+Shift+Tab"),
    palette(FrameIntent::SignOut, Said::Edit(EW::CmdSignOut), Said::Frame(FW::GroupGeneral)),
    chord(FrameIntent::CloseOtherSessions, Said::Edit(EW::CmdCloseOtherTabs), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::SessionAction, Said::Edit(EW::CmdSessionAction), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::ConfirmDelete, Said::Edit(EW::CmdConfirmDelete), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::CancelDelete, Said::Edit(EW::CmdCancelDelete), Said::Frame(FW::GroupSessions), "Escape"),
    chord(FrameIntent::OpenChange, Said::Edit(EW::CmdOpenChange), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::CloseChange, Said::Edit(EW::CmdCloseChange), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::ExpandFold, Said::Edit(EW::CmdExpandFold), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::ConfirmRevert, Said::Edit(EW::CmdConfirmRevert), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::CancelRevert, Said::Edit(EW::CmdCancelRevert), Said::Frame(FW::GroupSessions), "Escape"),
    chord(FrameIntent::Unrevert, Said::Edit(EW::CmdUnrevert), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::ConfirmRename, Said::Edit(EW::CmdConfirmRename), Said::Frame(FW::GroupSessions), "enter"),
    chord(FrameIntent::CancelRename, Said::Edit(EW::CmdCancelRename), Said::Frame(FW::GroupSessions), "Escape"),
    chord(FrameIntent::GoBack, Said::Nav(NW::CmdGoBack), Said::Frame(FW::GroupGo), "Mod+["),
    chord(FrameIntent::GoForward, Said::Nav(NW::CmdGoForward), Said::Frame(FW::GroupGo), "Mod+]"),
    chord(FrameIntent::PrevSession, Said::Nav(NW::CmdPreviousSession), Said::Frame(FW::GroupSessions), "Alt+Up"),
    chord(FrameIntent::NextSession, Said::Nav(NW::CmdNextSession), Said::Frame(FW::GroupSessions), "Alt+Down"),
    chord(FrameIntent::PrevUnseen, Said::Nav(NW::CmdPreviousUnseen), Said::Frame(FW::GroupSessions), "Alt+Shift+Up"),
    chord(FrameIntent::NextUnseen, Said::Nav(NW::CmdNextUnseen), Said::Frame(FW::GroupSessions), "Alt+Shift+Down"),
    chord(FrameIntent::SearchSessions, Said::Nav(NW::CmdSearchSessions), Said::Frame(FW::GroupSessions), "Mod+Shift+F"),
    chord(FrameIntent::ReopenClosedSession, Said::Nav(NW::CmdReopenTab), Said::Frame(FW::GroupSessions), "Mod+Shift+T"),
    chord(FrameIntent::ToggleFullscreen, Said::Nav(NW::CmdFullScreen), Said::Frame(FW::GroupView), "F11"),
    palette(FrameIntent::About, Said::Nav(NW::CmdAbout), Said::Frame(FW::GroupGeneral)),
    palette(FrameIntent::ExportLogs, Said::Nav(NW::CmdLogs), Said::Frame(FW::GroupGeneral)),
    palette(FrameIntent::Quit, Said::Nav(NW::CmdQuit), Said::Frame(FW::GroupGeneral)),
    chord(FrameIntent::ZoomIn, Said::Nav(NW::CmdZoomIn), Said::Frame(FW::GroupView), "Mod+="),
    chord(FrameIntent::ZoomOut, Said::Nav(NW::CmdZoomOut), Said::Frame(FW::GroupView), "Mod+-"),
    chord(FrameIntent::ZoomReset, Said::Nav(NW::CmdZoomReset), Said::Frame(FW::GroupView), "Mod+0"),
    palette(FrameIntent::CheckForUpdates, Said::Update(UW::CmdCheck), Said::Update(UW::GroupUpdates)),
    palette(FrameIntent::UpdateDownload, Said::Update(UW::CmdDownload), Said::Update(UW::GroupUpdates)),
    palette(FrameIntent::UpdateCancel, Said::Update(UW::CmdCancel), Said::Update(UW::GroupUpdates)),
    palette(FrameIntent::UpdateRestart, Said::Update(UW::CmdRestart), Said::Update(UW::GroupUpdates)),
    palette(FrameIntent::UpdateLater, Said::Update(UW::CmdLater), Said::Update(UW::GroupUpdates)),
    palette(FrameIntent::ShowReleaseNotes, Said::Update(UW::CmdNotes), Said::Update(UW::GroupUpdates)),
    chord(FrameIntent::SelectLayer, Said::Nav(NW::CmdSelectLayer), Said::Frame(FW::GroupView), "enter"),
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
    palette_entries_in(offers, Locale::En)
}

// Why: as [`palette_entries`], in the person's language.
#[must_use]
pub fn palette_entries_in(offers: FrameOffers, locale: Locale) -> Vec<PaletteEntry> {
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
                    | "CloseSession"
                    | "SignOut"
                    | "CloseOtherSessions"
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
            let entry = PaletteEntry::new(c.id, c.label_in(locale), c.group_in(locale));
            match c.keybind_label() {
                Some(label) => entry.keybind(label),
                None => entry,
            }
        })
        .collect()
}
