// The presence avatars' list and timers, as the web workspace's presence.js:
// a beat at once and every 20 s repeating the session's mode, a reread every
// minute, arrivals keyed by person and source, and the faces with where each
// person's caret is.

use systemprompt_drive::collab::session::PresenceMode;
use systemprompt_identifiers::UserId;
use systemprompt_ui_views::editor::collab::{
    CollabEditor, CollabPresence, CollabPresenceEffect as P, CollabSource, HEARTBEAT_MS, REREAD_MS,
};

fn editor(user: &str, mode: PresenceMode, source: CollabSource) -> CollabEditor {
    CollabEditor {
        user: UserId::new(user),
        name: user.to_uppercase(),
        mode,
        source,
    }
}

const fn fx(beat: Option<PresenceMode>, reread: bool, wake: u64) -> P {
    P { beat, reread, wake }
}

#[test]
fn it_beats_and_reads_at_once_then_on_its_cadence() {
    let (mut p, first) = CollabPresence::start(0);
    assert_eq!(first, fx(Some(PresenceMode::Viewing), true, HEARTBEAT_MS));
    assert_eq!(p.tick(HEARTBEAT_MS - 1), fx(None, false, HEARTBEAT_MS));
    p.hold(PresenceMode::Editing);
    assert_eq!(
        p.tick(HEARTBEAT_MS),
        fx(Some(PresenceMode::Editing), false, 2 * HEARTBEAT_MS)
    );
    p.tick(2 * HEARTBEAT_MS);
    assert_eq!(
        p.tick(REREAD_MS),
        fx(Some(PresenceMode::Editing), true, REREAD_MS + HEARTBEAT_MS)
    );
}

#[test]
fn arrivals_replace_by_person_and_source_and_a_reread_replaces_all() {
    let (mut p, _) = CollabPresence::start(0);
    p.arrived(editor("ana", PresenceMode::Viewing, CollabSource::Web));
    p.arrived(editor(
        "ana",
        PresenceMode::Editing,
        CollabSource::Assistant,
    ));
    p.arrived(editor("ana", PresenceMode::Editing, CollabSource::Web));
    assert_eq!(p.editors().len(), 2);
    assert_eq!(p.editors()[0].mode, PresenceMode::Editing);
    p.reread(vec![editor(
        "bo",
        PresenceMode::Commenting,
        CollabSource::Web,
    )]);
    assert_eq!(p.editors().len(), 1);
}

#[test]
fn faces_name_the_assistant_and_where_each_caret_is() {
    let (mut p, _) = CollabPresence::start(0);
    p.arrived(editor("ana", PresenceMode::Editing, CollabSource::Web));
    p.arrived(editor(
        "ana",
        PresenceMode::Editing,
        CollabSource::Assistant,
    ));
    let faces = p.faces(|user| (user.as_str() == "ana").then(|| "Intro".to_owned()));
    assert_eq!(faces[0].row, "ana");
    assert!(!faces[0].assistant);
    assert_eq!(faces[1].row, "ana|assistant");
    assert!(faces[1].assistant);
    assert_eq!(faces[1].place.as_deref(), Some("Intro"));
}
