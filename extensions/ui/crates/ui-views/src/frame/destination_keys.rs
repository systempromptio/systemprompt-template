//! Each destination's own key: the chord that opens the Inbox, Drive,
//! Brain, Governance or Settings from anywhere in the window, for the
//! window's chords, the shortcuts sheet and the palette's destination
//! entries.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::palette::PaletteEntry;
use systemprompt_ui_components::shortcut::{self, Platform};

use super::strings::{FrameWords, english};

// Why: the inbox's page id, which its destination key opens.
const INBOX_ID: &str = "notifications";

/// A destination's own key: the destination's id as the host names its
/// page, the words the shortcuts sheet lists it under, and the chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestinationKey {
    pub id: &'static str,
    pub label: &'static str,
    pub keybind: &'static str,
    pub(crate) said: FrameWords,
}

impl DestinationKey {
    // Why: `label` is the English name; this is the person's.
    #[must_use]
    pub fn label_in(&self, locale: Locale) -> &'static str {
        self.said.text(locale)
    }
}

// Why: every optional destination has a key of its own, chosen against the
// whole key table. The window previews these before any row, so
// Mod+Shift+A would take the dock's Always allow from it, and Mod+Shift+G
// is the pickers'; Governance takes L. A destination the instance refuses
// keeps its key, which then does nothing, as its row takes no press.
const DESTINATION_KEYS: &[DestinationKey] = &[
    DestinationKey {
        id: INBOX_ID,
        label: english(FrameWords::CmdGoInbox),
        said: FrameWords::CmdGoInbox,
        keybind: "Mod+Shift+I",
    },
    DestinationKey {
        id: "drive",
        label: english(FrameWords::CmdGoDrive),
        said: FrameWords::CmdGoDrive,
        keybind: "Mod+Shift+D",
    },
    DestinationKey {
        id: "brain",
        label: english(FrameWords::CmdGoBrain),
        said: FrameWords::CmdGoBrain,
        keybind: "Mod+Shift+B",
    },
    DestinationKey {
        id: "governance",
        label: english(FrameWords::CmdGoGovernance),
        said: FrameWords::CmdGoGovernance,
        keybind: "Mod+Shift+L",
    },
    DestinationKey {
        id: "settings",
        label: english(FrameWords::CmdGoSettings),
        said: FrameWords::CmdGoSettings,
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
    destination_entries_in(destinations, Locale::En)
}

// Why: as [`destination_entries`], with the group in the person's language.
#[must_use]
pub fn destination_entries_in(
    destinations: &[super::Destination],
    locale: Locale,
) -> Vec<PaletteEntry> {
    destinations
        .iter()
        .map(|d| {
            let mut entry = PaletteEntry::new(
                format!("OpenDestination:{}", d.id),
                d.label.clone(),
                FrameWords::GroupGo.text(locale),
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
