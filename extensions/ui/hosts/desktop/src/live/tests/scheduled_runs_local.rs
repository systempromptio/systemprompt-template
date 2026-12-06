//! A run the runner began on this device carries its session: the map
//! finds it, and opening the run selects that session.

use serde_json::json;
use systemprompt_routines::store::{StoredRoutines, StoredRun};
use systemprompt_ui_views::transcript::RowRef;

use super::super::Page;
use super::super::scheduled::desks;
use super::super::scheduled::runs::{local_session, session_of};
use super::{session, signed_in};

fn local(id: &str, conversation: &serde_json::Value) -> StoredRun {
    serde_json::from_value(json!({
        "id": id,
        "routine": "rtn_digest",
        "trigger": "manual",
        "title": "Morning digest",
        "state": "ok",
        "viewed": false,
        "conversation": conversation,
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn store() -> StoredRoutines {
    let id = session(3);
    let held: &str = id.as_ref();
    StoredRoutines {
        runs: vec![
            local(
                "run_local",
                &json!({ "kind": "session", "server": "local", "session": held, "anchor": "a" }),
            ),
            local("run_read_only", &json!({ "kind": "transcript" })),
        ],
        ..StoredRoutines::default()
    }
}

#[test]
fn a_local_run_carries_its_session_link() {
    let store = store();
    assert_eq!(session_of(&store.runs[0]), Some(session(3)));
    assert_eq!(session_of(&store.runs[1]), None);
    assert_eq!(
        local_session(Some(&store), &RowRef("run_local".to_owned())),
        Some(session(3))
    );
    assert_eq!(
        local_session(Some(&store), &RowRef("run_read_only".to_owned())),
        None
    );
}

#[test]
fn opening_a_local_run_selects_its_session() {
    let mut app = signed_in();
    app.scheduled_source.store = Some(store());
    desks::open_run(&mut app, &RowRef("run_local".to_owned()));
    assert!(matches!(app.page, Page::Session));
    assert_eq!(app.current(), Some(&session(3)));
}
