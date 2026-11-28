//! The sidebar's rows: subagent sessions under their parent, orphans, and
//! what a search matches.

use std::collections::HashSet;
use std::path::PathBuf;

use chrono::{DateTime, NaiveDate, Utc};
use systemprompt_engine::store::{DiffSummary, JsonMap, ProjectId, Session, SessionId};
use systemprompt_harness_views::state::session_list::{SessionList, SessionRow};

fn session(title: &str, updated_at: i64, parent: Option<&SessionId>) -> Session {
    Session {
        id: SessionId::mint(&crate::IDS),
        project_id: ProjectId::mint(&crate::IDS),
        parent_id: parent.cloned(),
        directory: PathBuf::from("/work"),
        title: title.to_owned(),
        agent: None,
        model: None,
        permission: None,
        revert: None,
        summary: DiffSummary::default(),
        metadata: JsonMap::new(),
        created_at: updated_at,
        updated_at,
        archived_at: None,
    }
}

fn day(ms: i64) -> NaiveDate {
    DateTime::<Utc>::from_timestamp_millis(ms)
        .map(|time| time.date_naive())
        .unwrap_or_default()
}

fn shown(list: &SessionList, query: &str, expanded: &HashSet<SessionId>) -> Vec<String> {
    list.rows(query, day(0), expanded, day)
        .into_iter()
        .filter_map(|row| match row {
            SessionRow::Session { id, .. } => list.get(&id).map(|s| s.title.clone()),
            SessionRow::Header(_) => None,
        })
        .collect()
}

#[test]
fn subagent_sessions_show_only_under_an_expanded_parent() {
    let mut list = SessionList::default();
    let parent = session("parent", 10, None);
    let child = session("child", 11, Some(&parent.id));
    let id = parent.id.clone();
    list.replace(vec![parent], vec![child]);
    assert_eq!(shown(&list, "", &HashSet::new()), ["parent"]);
    assert_eq!(shown(&list, "", &HashSet::from([id])), ["parent", "child"]);
}

#[test]
fn a_search_matches_session_titles_not_their_day_group() {
    let mut list = SessionList::default();
    list.replace(vec![session("Fix the build", 10, None)], Vec::new());
    assert_eq!(shown(&list, "build", &HashSet::new()), ["Fix the build"]);
    assert!(shown(&list, "today", &HashSet::new()).is_empty());
}

#[test]
#[ignore = "parity ledger: a subagent session whose parent is not listed is not shown at all"]
fn an_orphan_subagent_session_is_listed_as_a_root() {
    let mut list = SessionList::default();
    let missing = SessionId::mint(&crate::IDS);
    list.replace(Vec::new(), vec![session("orphan", 10, Some(&missing))]);
    assert_eq!(shown(&list, "", &HashSet::new()), ["orphan"]);
}
