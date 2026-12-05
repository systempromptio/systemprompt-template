//! The session list and the open session: the list as read and as the
//! store changes it, a failed read kept apart from the rows, selecting and
//! starting a session, and the session the last window had open.

use systemprompt_device::view::AccountStatus;
use systemprompt_engine::store::{Change, ProjectId, SessionId};
use systemprompt_models::session::{DiffSummary, JsonMap, Session};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;

use super::super::effect::Listed;
use super::super::prefs::first_window;
use super::super::work::WorkEffect;
use super::super::{Effect, Event, LiveApp, Prefs, Start, intents};
use super::{account, failed, session, signed_in};

pub(super) fn row(n: u64, updated_at: i64) -> Session {
    Session {
        id: session(n),
        project_id: ProjectId::parse(&format!("prj_{:026x}", 1)).unwrap_or_else(|e| panic!("{e}")),
        parent_id: None,
        directory: "/work/acme".into(),
        title: format!("Session {n}"),
        agent: None,
        model: None,
        permission: None,
        revert: None,
        summary: DiffSummary::default(),
        metadata: JsonMap::new(),
        created_at: 1,
        updated_at,
        archived_at: None,
    }
}

fn listed(rows: Vec<Session>) -> Event {
    Event::Sessions(Ok(Listed {
        roots: rows,
        children: Vec::new(),
    }))
}

fn ids(app: &LiveApp) -> Vec<SessionId> {
    app.sessions.roots().iter().map(|s| s.id.clone()).collect()
}

fn reopened(open: &SessionId) -> LiveApp {
    let mut window = first_window();
    window.route = Some(open.as_str().to_owned());
    let mut app = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project: Some("/work/acme".into()),
        prefs: Prefs {
            window: Some(window),
            ..Prefs::default()
        },
        default_instance: None,
        ..Start::default()
    });
    app.take_effects();
    app
}

#[test]
fn the_list_shows_the_newest_session_first() {
    let mut app = signed_in();
    assert!(app.listing);
    app.on(listed(vec![row(1, 10), row(2, 30), row(3, 20)]));
    assert!(!app.listing);
    assert!(app.list_failed.is_none());
    assert_eq!(ids(&app), [session(2), session(3), session(1)]);
}

#[test]
fn a_failed_read_keeps_the_rows_already_listed() {
    let mut app = signed_in();
    app.on(listed(vec![row(1, 10)]));
    app.on(Event::Sessions(Err(failed("the store is locked"))));
    assert!(!app.listing);
    assert_eq!(app.list_failed.as_deref(), Some("the store is locked"));
    assert!(app.sessions.contains(&session(1)));
    intents::frame(&mut app, FrameIntent::RetrySessions);
    app.on(listed(vec![row(2, 10)]));
    assert!(app.list_failed.is_none());
    assert_eq!(ids(&app), [session(2)]);
}

#[test]
fn store_changes_in_the_project_keep_the_list_current() {
    let mut app = signed_in();
    app.on(listed(vec![row(1, 10)]));
    let mut elsewhere = row(2, 20);
    elsewhere.directory = "/work/other".into();
    let mut archived = row(1, 30);
    archived.archived_at = Some(30);
    app.on(Event::Changes(vec![Change::SessionCreated(Box::new(row(
        3, 20,
    )))]));
    app.on(Event::Changes(vec![Change::SessionCreated(Box::new(
        elsewhere,
    ))]));
    assert_eq!(ids(&app), [session(3), session(1)]);
    app.on(Event::Changes(vec![Change::SessionUpdated(Box::new(
        archived,
    ))]));
    assert_eq!(ids(&app), [session(3)]);
    app.on(Event::Changes(vec![Change::SessionDeleted {
        id: session(3),
        project_id: row(3, 20).project_id,
        parent_id: None,
    }]));
    assert!(app.sessions.is_empty());
}

#[test]
fn selecting_a_session_loads_it_once() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    assert_eq!(app.current(), Some(&session(1)));
    assert!(
        matches!(&app.take_effects()[..], [Effect::Load(id), Effect::Work(WorkEffect::LoadArtifacts(of))] if *id == session(1) && *of == session(1))
    );
    intents::frame(&mut app, FrameIntent::SelectSession(session(2)));
    assert_eq!(app.current(), Some(&session(2)));
    assert!(
        matches!(&app.take_effects()[..], [Effect::Load(id), Effect::Work(WorkEffect::LoadArtifacts(of))] if *id == session(2) && *of == session(2))
    );
}

#[test]
fn a_new_session_leaves_the_open_one_and_keeps_its_draft_for_it() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    app.take_effects();
    app.composer.draft = TextEdit::new("Next question");
    intents::frame(&mut app, FrameIntent::NewSession);
    assert!(app.open.is_none());
    // Why: drafts are per session; the new session starts with its own.
    assert_eq!(app.composer.draft.text, "");
    assert!(matches!(&app.take_effects()[..], [Effect::FocusInput]));
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    assert_eq!(app.composer.draft.text, "Next question");
}

#[test]
fn a_started_session_is_listed_and_opened() {
    let mut app = signed_in();
    app.on(Event::Started(Ok(row(4, 40))));
    assert_eq!(app.current(), Some(&session(4)));
    assert!(app.sessions.contains(&session(4)));
    assert!(app.open.as_ref().is_some_and(|o| o.loaded));
}

#[test]
fn a_fallen_behind_feed_reads_the_list_and_the_open_session_again() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    app.take_effects();
    app.on(Event::Lagged);
    let effects = app.take_effects();
    assert!(
        matches!(&effects[..], [Effect::Load(id), Effect::ListSessions(dir)] if *id == session(1) && dir.ends_with("acme"))
    );
}

#[test]
fn a_relaunch_reopens_the_saved_session_once_the_list_holds_it() {
    let mut app = reopened(&session(5));
    assert_eq!(app.restore, Some(session(5)));
    assert!(app.open.is_none());
    app.on(listed(vec![row(5, 10), row(6, 20)]));
    assert!(app.restore.is_none());
    assert_eq!(app.current(), Some(&session(5)));
    assert!(
        matches!(&app.take_effects()[..], [Effect::Load(id), Effect::Work(WorkEffect::LoadArtifacts(_))] if *id == session(5))
    );
}

#[test]
fn a_saved_session_the_list_no_longer_holds_opens_home() {
    let mut app = reopened(&session(7));
    app.on(listed(vec![row(6, 20)]));
    assert!(app.restore.is_none());
    assert!(app.open.is_none());
    assert_eq!(app.take_effects().len(), 0);
    app.on(listed(vec![row(7, 20)]));
    assert!(app.open.is_none());
}
