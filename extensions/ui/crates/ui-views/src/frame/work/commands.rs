//! The working pane's command table: every [`WorkIntent`] with its
//! keybinding, its palette entry, or both, in the frame's
//! [`FrameCommand`](super::super::FrameCommand) shape. The side toggles
//! carry the window's chords; an intent that acts on one control (a
//! subject opened, a divider stepped, a proposal answered) is bound to the
//! key that acts on the focused control, as the frame's row intents are.
//! The intent-coverage gate reads the `chord(` and `palette(` lines.

use systemprompt_ui_components::palette::PaletteEntry;

use super::super::{FrameCommand, strings as frame_strings};
use super::{PANE_CHORD, SIDEBAR_CHORD, WorkIntent, strings};

// Why: each line names its intent as `WorkIntent::Variant` so the gate can
// read it, and the macro takes the variant's name as the command id.
macro_rules! commands {
    ($($kind:ident(WorkIntent::$variant:ident, $label:expr, $group:expr $(, $key:expr)?)),* $(,)?) => {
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
    chord(WorkIntent::ToggleSidebar, frame_strings::CMD_TOGGLE_SIDEBAR, frame_strings::GROUP_VIEW, SIDEBAR_CHORD),
    chord(WorkIntent::TogglePane, strings::CMD_TOGGLE_PANE, frame_strings::GROUP_VIEW, PANE_CHORD),
    chord(WorkIntent::ResizeSidebar, strings::RESIZE_SIDEBAR, frame_strings::GROUP_VIEW, "left"),
    chord(WorkIntent::ResizePane, strings::RESIZE_PANE, frame_strings::GROUP_VIEW, "left"),
    chord(WorkIntent::Open, strings::SHOW_IN_PANE, frame_strings::GROUP_VIEW, "enter"),
    palette(WorkIntent::Back, strings::CMD_BACK, frame_strings::GROUP_VIEW),
    palette(WorkIntent::Forward, strings::CMD_FORWARD, frame_strings::GROUP_VIEW),
    palette(WorkIntent::Close, strings::CLOSE_PANE, frame_strings::GROUP_VIEW),
    palette(WorkIntent::AskAbout, strings::ASK_ABOUT, frame_strings::GROUP_VIEW),
    palette(WorkIntent::ClearBinding, strings::CMD_CLEAR_BINDING, frame_strings::GROUP_VIEW),
    chord(WorkIntent::AcceptProposal, strings::ACCEPT, frame_strings::GROUP_VIEW, "enter"),
    chord(WorkIntent::RejectProposal, strings::REJECT, frame_strings::GROUP_VIEW, "enter"),
    chord(WorkIntent::AcceptAllProposals, strings::ACCEPT_ALL, frame_strings::GROUP_VIEW, "enter"),
    chord(WorkIntent::ReloadProposals, strings::RELOAD, frame_strings::GROUP_VIEW, "enter"),
];

// Why: one table, in the order Settings > Shortcuts and the palette list it.
#[must_use]
pub const fn work_commands() -> &'static [FrameCommand] {
    COMMANDS
}

// Why: the palette lists the entries that need no focused control and no
// chord: the pane's history, Close, Ask about this and Clear. The side
// toggles are listed once, by the frame's table.
#[must_use]
pub fn work_palette_entries() -> Vec<PaletteEntry> {
    COMMANDS
        .iter()
        .filter(|c| c.keybind.is_none())
        .map(|c| PaletteEntry::new(c.id, c.label, c.group))
        .collect()
}

// Why: the intent a chosen palette entry asks for, by its id.
#[must_use]
pub fn palette_intent(id: &str) -> Option<WorkIntent> {
    match id {
        "Back" => Some(WorkIntent::Back),
        "Forward" => Some(WorkIntent::Forward),
        "Close" => Some(WorkIntent::Close),
        "AskAbout" => Some(WorkIntent::AskAbout),
        "ClearBinding" => Some(WorkIntent::ClearBinding),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_palette_entry_names_an_intent() {
        let entries = work_palette_entries();
        assert_eq!(entries.len(), 5);
        for entry in entries {
            assert!(
                palette_intent(&entry.id).is_some(),
                "{} names no intent",
                entry.id
            );
        }
    }

    #[test]
    fn the_side_toggles_carry_the_window_chords() {
        let key = |id: &str| {
            work_commands()
                .iter()
                .find(|c| c.id == id)
                .and_then(|c| c.keybind)
        };
        assert_eq!(key("ToggleSidebar"), Some(SIDEBAR_CHORD));
        assert_eq!(key("TogglePane"), Some(PANE_CHORD));
    }
}
