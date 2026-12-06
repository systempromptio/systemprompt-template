//! The model chip follows the open session (`DynWork`'s model selection):
//! a different model another client commits to the open session replaces
//! the pick, the same model keeps it, and another session changes nothing.

use systemprompt_engine::store::Change;
use systemprompt_models::session::Session;

use super::super::{Event, LiveApp, OpenSession};
use super::sessions::row;
use super::signed_in;

fn with_model(n: u64, model: &str) -> Session {
    let mut session = row(n, 1);
    session.model = Some(model.to_owned());
    session
}

fn picked(model: &str) -> LiveApp {
    let mut app = signed_in();
    let session = with_model(1, "sonnet");
    let mut open = OpenSession::new(session.id.clone());
    open.session = Some(session);
    open.loaded = true;
    app.open = Some(open);
    app.model = Some(model.to_owned());
    app
}

fn committed(app: &mut LiveApp, n: u64, model: &str) {
    app.on(Event::Changes(vec![Change::SessionUpdated(Box::new(
        with_model(n, model),
    ))]));
}

#[test]
fn a_different_model_on_the_open_session_replaces_the_pick() {
    let mut app = picked("haiku");
    committed(&mut app, 1, "opus");
    assert_eq!(app.model, None, "the chip shows the session's model");
}

#[test]
fn the_same_model_keeps_the_pick() {
    let mut app = picked("haiku");
    committed(&mut app, 1, "sonnet");
    assert_eq!(app.model.as_deref(), Some("haiku"));
}

#[test]
fn another_session_changes_nothing() {
    let mut app = picked("haiku");
    committed(&mut app, 2, "opus");
    assert_eq!(app.model.as_deref(), Some("haiku"));
}
