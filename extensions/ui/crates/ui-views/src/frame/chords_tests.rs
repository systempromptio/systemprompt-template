//! The command spine's table: every new command has its id, its keys parse,
//! no window-wide chord shares its keys with another or with a
//! destination's, and the palette lists the commands that need no row.

use systemprompt_ui_components::theme::rune::Chord;

use super::destination_keys::destination_keys;
use super::{FrameIntent, FrameOffers, frame_commands, palette_entries};

const SPINE: [FrameIntent; 12] = [
    FrameIntent::GoBack,
    FrameIntent::GoForward,
    FrameIntent::PrevSession,
    FrameIntent::NextSession,
    FrameIntent::PrevUnseen,
    FrameIntent::NextUnseen,
    FrameIntent::SearchSessions,
    FrameIntent::ReopenClosedSession,
    FrameIntent::ToggleFullscreen,
    FrameIntent::About,
    FrameIntent::ExportLogs,
    FrameIntent::Quit,
];

// Why: the keys a row or a dialog takes where focus is, which many
// commands share by design.
const ROW_KEYS: [&str; 3] = ["enter", "Escape", "right"];

#[test]
fn each_spine_command_is_in_the_table_once() {
    for intent in &SPINE {
        let found = frame_commands()
            .iter()
            .filter(|c| c.id == intent.command_id())
            .count();
        assert_eq!(found, 1, "{intent:?}");
    }
}

#[test]
fn every_window_wide_chord_parses_and_none_is_shared() {
    let mut seen: Vec<(Chord, &str)> = Vec::new();
    let specs = frame_commands()
        .iter()
        .filter_map(|c| c.keybind)
        .filter(|spec| !ROW_KEYS.contains(spec))
        .chain(destination_keys().iter().map(|d| d.keybind));
    for spec in specs {
        let chord = Chord::parse(spec).unwrap_or_else(|why| panic!("{spec} does not parse: {why}"));
        if let Some((_, other)) = seen.iter().find(|(c, _)| *c == chord) {
            panic!("{spec} shares its keys with {other}");
        }
        seen.push((chord, spec));
    }
}

#[test]
fn the_palette_lists_every_spine_command() {
    let ids: Vec<String> = palette_entries(FrameOffers::ALL)
        .into_iter()
        .map(|e| e.id)
        .collect();
    for intent in &SPINE {
        assert!(ids.iter().any(|id| id == intent.command_id()), "{intent:?}");
    }
}
