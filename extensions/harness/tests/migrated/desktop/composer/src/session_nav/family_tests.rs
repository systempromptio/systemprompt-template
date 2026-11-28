//! The sidebar's view of a session family: children under their root, and a
//! subagent started by a subagent.

use std::collections::HashSet;
use std::path::PathBuf;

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

fn family() -> (SessionList, HashSet<SessionId>, [SessionId; 3]) {
    let root = session("root", 30, None);
    let child = session("child", 20, Some(&root.id));
    let grandchild = session("grandchild", 10, Some(&child.id));
    let ids = [root.id.clone(), child.id.clone(), grandchild.id.clone()];
    let mut list = SessionList::default();
    list.replace(vec![root], vec![child, grandchild]);
    let expanded: HashSet<SessionId> = ids.iter().cloned().collect();
    (list, expanded, ids)
}

fn shown(list: &SessionList, expanded: &HashSet<SessionId>) -> Vec<(SessionId, u8)> {
    list.rows("", Default::default(), expanded, |_| Default::default())
        .into_iter()
        .filter_map(|row| match row {
            SessionRow::Session { id, depth, .. } => Some((id, depth)),
            SessionRow::Header(_) => None,
        })
        .collect()
}

#[test]
fn an_expanded_root_lists_its_direct_child_under_it() {
    let (list, expanded, [root, child, _]) = family();
    let rows = shown(&list, &expanded);
    assert_eq!(rows.get(..2), Some(&[(root, 0), (child, 1)][..]));
}

#[test]
#[ignore = "parity ledger: a subagent started by a subagent is held under its parent but never listed in the root's family"]
fn a_subagent_of_a_subagent_is_listed_in_its_root_family() {
    let (list, expanded, [_, _, grandchild]) = family();
    assert!(
        shown(&list, &expanded)
            .iter()
            .any(|(id, _)| id == &grandchild)
    );
}
