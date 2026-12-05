//! The window-wide chords: the frame intent a key asks for, read from the
//! command table and the destinations' keys, and the open page's own chords
//! from its binding table.

use systemprompt_models::session::SessionId;
use systemprompt_ui_components::theme::rune::{Chord, KeyEvent};

use super::commands::command;
use super::destination_keys::destination_keys;
use super::work::{self, WorkIntent};
use super::{Dispatch, FrameIntent, FrameOffers};

// Why: the side a window-wide chord toggles, if `ev` is one and the
// side's control is wired. The window asks this before [`chord_intent`].
pub(super) fn work_chord(ev: &KeyEvent, offers: FrameOffers) -> Option<WorkIntent> {
    work::chord_for(ev).filter(|intent| offers.admits(&FrameIntent::Work(intent.clone())))
}

// Why: the frame intent a window-wide chord asks for, if `ev` is one.
// `tab` is the open session, which the close chord acts on; with none it
// does nothing.
pub(super) fn chord_intent(
    ev: &KeyEvent,
    offers: FrameOffers,
    tab: Option<&SessionId>,
) -> Option<FrameIntent> {
    let global = [
        FrameIntent::OpenPalette,
        FrameIntent::NewSession,
        FrameIntent::OpenProjectSwitcher,
        FrameIntent::OpenHome,
        FrameIntent::PrevOpenSession,
        FrameIntent::NextOpenSession,
        FrameIntent::GoBack,
        FrameIntent::GoForward,
        FrameIntent::PrevSession,
        FrameIntent::NextSession,
        FrameIntent::PrevUnseen,
        FrameIntent::NextUnseen,
        FrameIntent::SearchSessions,
        FrameIntent::ReopenClosedSession,
        FrameIntent::ToggleFullscreen,
        FrameIntent::ZoomIn,
        FrameIntent::ZoomOut,
        FrameIntent::ZoomReset,
    ];
    let matches = |spec: &str| Chord::parse(spec).is_ok_and(|chord| chord.matches(ev));
    let close = command("CloseSession").and_then(|c| c.keybind);
    if let Some(id) = tab
        && close.is_some_and(matches)
    {
        return Some(FrameIntent::CloseSession(id.clone()));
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
            destination_keys()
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

// Why: as [`frame_key`], with the open session: `tab` is the one the close
// chord reaches with nothing focused. A side's chord arrives as
// `FrameIntent::Work`.
pub fn frame_key_with<S>(
    state: &mut S,
    ev: &KeyEvent,
    offers: FrameOffers,
    tab: Option<&SessionId>,
    send: Dispatch<S>,
) -> bool {
    let intent = work_chord(ev, offers)
        .map(FrameIntent::Work)
        .or_else(|| chord_intent(ev, offers, tab));
    intent.is_some_and(|intent| {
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
