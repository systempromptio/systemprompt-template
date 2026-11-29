//! Where a submission goes, which project load still applies, which sessions
//! belong to the open project, and a session's shown title.

use std::path::{Path, PathBuf};

use systemprompt_engine::run::Delivery;
use systemprompt_engine::store::{DiffSummary, JsonMap, ProjectId, Session, SessionId};
use systemprompt_harness::client::screen::composer::{
    Intent, Submission, SubmitRoute, submit_route,
};
use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_harness_views::state::rules::{
    LinkedSessionProject, linked_session_project, load_applies, owns,
};
use systemprompt_harness_views::state::session_model::SessionModel;

fn session(project: &ProjectId, directory: &str, title: &str) -> Session {
    Session {
        id: SessionId::mint(&crate::IDS),
        project_id: project.clone(),
        parent_id: None,
        directory: PathBuf::from(directory),
        title: title.to_owned(),
        agent: None,
        model: None,
        permission: None,
        revert: None,
        summary: DiffSummary::default(),
        metadata: JsonMap::new(),
        created_at: 1,
        updated_at: 1,
        archived_at: None,
    }
}

#[test]
fn an_empty_submission_goes_nowhere() {
    let blank = Submission::text("  \n ", Delivery::Steer);
    assert_eq!(submit_route(blank.clone(), true, &[]), SubmitRoute::Nothing);
    assert_eq!(submit_route(blank, false, &[]), SubmitRoute::Nothing);
}

#[test]
fn a_first_prompt_goes_to_a_session_created_for_it() {
    let first = Submission::text("start here", Delivery::Steer);
    assert_eq!(
        submit_route(first.clone(), false, &[]),
        SubmitRoute::NewSession(first.clone())
    );
    assert_eq!(
        submit_route(first.clone(), true, &[]),
        SubmitRoute::Session(Intent::Prompt(first))
    );
}

#[test]
fn a_project_load_for_a_project_no_longer_open_is_ignored() {
    let loaded = Path::new("/work/a");
    assert!(load_applies(Some(Path::new("/work/a")), loaded));
    assert!(!load_applies(Some(Path::new("/work/b")), loaded));
    assert!(!load_applies(None, loaded));
}

#[test]
fn sessions_are_filtered_to_the_open_project() {
    let open = ProjectId::mint(&crate::IDS);
    let other = ProjectId::mint(&crate::IDS);
    let mine = session(&open, "/work/a", "mine");
    let theirs = session(&other, "/work/a", "theirs");
    assert!(owns(Some(&open), Path::new("/work/a"), &mine));
    assert!(!owns(Some(&open), Path::new("/work/a"), &theirs));
    assert!(owns(None, Path::new("/work/a"), &theirs));
    assert!(!owns(None, Path::new("/work/b"), &theirs));
}

#[test]
fn a_blank_session_title_falls_back_to_the_untitled_label() {
    let project = ProjectId::mint(&crate::IDS);
    let mut model = SessionModel::new(SessionId::mint(&crate::IDS));
    assert_eq!(model.header(), HeaderState::Loading);
    model.session = Some(session(&project, "/work", "   "));
    assert!(matches!(model.header(), HeaderState::Ready(header) if header.title.is_none()));
    model.session = Some(session(&project, "/work", "Fix the build"));
    assert!(
        matches!(model.header(), HeaderState::Ready(header) if header.title.as_deref() == Some("Fix the build"))
    );
}

#[test]
fn a_linked_session_opens_its_own_project() {
    let session = Path::new("/work/proj");
    assert_eq!(
        linked_session_project(Some(Path::new("/home/me")), session, true),
        LinkedSessionProject::Switch(PathBuf::from("/work/proj"))
    );
    assert_eq!(
        linked_session_project(None, session, true),
        LinkedSessionProject::Switch(PathBuf::from("/work/proj"))
    );
}

#[test]
fn a_linked_session_of_the_open_project_keeps_it() {
    let session = Path::new("/work/proj");
    assert_eq!(
        linked_session_project(Some(session), session, true),
        LinkedSessionProject::Stay
    );
}

#[test]
fn a_linked_session_whose_directory_is_gone_keeps_the_open_project() {
    assert_eq!(
        linked_session_project(Some(Path::new("/home/me")), Path::new("/gone"), false),
        LinkedSessionProject::Stay
    );
}
