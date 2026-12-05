//! The empty session (no session open yet, the conversation's page) and
//! the walk: the pane toggle opens the pane there with nothing to show
//! beside it, and the session search's options are reported to the walk
//! keyed by session id, as the project options are.

use systemprompt_engine::store::ProjectId;
use systemprompt_models::session::{DiffSummary, JsonMap, Session};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::pickers::PickerList;

use super::super::effect::Listed;
use super::super::{Event, Page, drive, intents};
use super::{session, signed_in};

#[test]
fn the_pane_toggle_opens_and_closes_the_pane_on_an_empty_session() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::NewSession);
    assert!(app.open.is_none(), "a new session has nothing open yet");
    assert_eq!(app.page, Page::Session);
    assert!(!app.work.side.open);
    intents::frame(&mut app, FrameIntent::Work(WorkIntent::TogglePane));
    assert!(
        app.work.side.open,
        "the press opens the pane with no subject"
    );
    assert!(app.work.pane.is_empty(), "there is no session to detail");
    intents::frame(&mut app, FrameIntent::Work(WorkIntent::TogglePane));
    assert!(!app.work.side.open);
}

#[test]
fn the_session_search_options_are_reported_by_session_id() {
    let mut app = signed_in();
    let id = session(5);
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![Session {
            id: id.clone(),
            project_id: ProjectId::parse(&format!("prj_{:026x}", 1))
                .unwrap_or_else(|e| panic!("{e}")),
            parent_id: None,
            directory: "/work/acme".into(),
            title: "Session 5".to_owned(),
            agent: None,
            model: None,
            permission: None,
            revert: None,
            summary: DiffSummary::default(),
            metadata: JsonMap::new(),
            created_at: 1,
            updated_at: 2,
            archived_at: None,
        }],
        children: Vec::new(),
    })));
    assert!(matches!(app.session_list(), PickerList::Ready(items) if !items.is_empty()));
    let want = format!("picker-option-{}", id.as_str());
    assert!(drive::row_keys(&app).contains(&want), "{want} is reported");
}
