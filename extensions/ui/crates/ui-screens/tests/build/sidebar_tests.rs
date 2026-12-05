use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use systemprompt_engine::run::RunStatus;
use systemprompt_harness::client::screen::sidebar::{
    DayBucket, EmptyList, SessionEntry, SessionList, SessionRow, SidebarInput, SidebarModel,
    SidebarRow, bucket, empty_list, sidebar_model,
};

use super::support::{child, id, session};

const DAY_MS: i64 = 86_400_000;

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, 29).unwrap()
}

// Update times count days from ten days before today, so `NOW` is today.
const NOW: i64 = 10 * DAY_MS;

fn day_of(updated_at: i64) -> NaiveDate {
    today() - chrono::Days::new(10) + chrono::Days::new(u64::try_from(updated_at / DAY_MS).unwrap())
}

#[test]
fn buckets_follow_the_day_distance() {
    let at = |days: u64| today() - chrono::Days::new(days);
    assert_eq!(
        bucket(today(), today() + chrono::Days::new(1)),
        DayBucket::Today
    );
    assert_eq!(bucket(today(), at(0)), DayBucket::Today);
    assert_eq!(bucket(today(), at(1)), DayBucket::Yesterday);
    assert_eq!(bucket(today(), at(7)), DayBucket::PreviousWeek);
    assert_eq!(bucket(today(), at(30)), DayBucket::PreviousMonth);
    assert_eq!(bucket(today(), at(31)), DayBucket::Older);
}

#[test]
fn empty_list_says_loading_then_none_then_no_match() {
    assert_eq!(empty_list(true, "x"), EmptyList::Loading);
    assert_eq!(empty_list(false, "  "), EmptyList::NoSessions);
    assert_eq!(empty_list(false, "x"), EmptyList::NoMatches);
}

#[test]
fn roots_list_newest_first_grouped_by_day() {
    let mut list = SessionList::default();
    list.replace(
        vec![session(1, "old", 7 * DAY_MS), session(2, "new", NOW)],
        vec![child(3, 1, "sub", 7 * DAY_MS)],
    );
    let rows = list.rows("", today(), &HashSet::new(), day_of);
    assert_eq!(
        rows,
        vec![
            SessionRow::Header(DayBucket::Today),
            SessionRow::Session {
                id: id(2),
                depth: 0,
                has_children: false,
                expanded: false
            },
            SessionRow::Header(DayBucket::PreviousWeek),
            SessionRow::Session {
                id: id(1),
                depth: 0,
                has_children: true,
                expanded: false
            },
        ]
    );
}

#[test]
fn an_expanded_parent_lists_its_children() {
    let mut list = SessionList::default();
    list.replace(vec![session(1, "root", NOW)], vec![child(2, 1, "sub", NOW)]);
    let rows = list.rows("", today(), &HashSet::from([id(1)]), day_of);
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[2],
        SessionRow::Session {
            id: id(2),
            depth: 1,
            has_children: false,
            expanded: false
        }
    );
}

#[test]
fn a_search_hit_on_a_child_opens_its_parent() {
    let mut list = SessionList::default();
    list.replace(
        vec![session(1, "root", NOW), session(4, "other", NOW)],
        vec![child(2, 1, "Needle", NOW), child(3, 1, "hay", NOW)],
    );
    let rows = list.rows("needle", today(), &HashSet::new(), day_of);
    let ids: Vec<_> = rows
        .iter()
        .filter_map(|row| match row {
            SessionRow::Session { id, .. } => Some(id.clone()),
            SessionRow::Header(_) => None,
        })
        .collect();
    assert_eq!(ids, vec![id(1), id(2)]);
}

#[test]
fn upsert_replaces_reorders_and_archiving_removes() {
    let mut list = SessionList::default();
    assert!(list.upsert(session(1, "a", 1)));
    assert!(list.upsert(session(2, "b", 2)));
    assert!(!list.upsert(session(1, "a", 1)));
    assert!(list.upsert(session(1, "a", 3)));
    assert_eq!(list.roots()[0].id, id(1));
    let mut archived = session(1, "a", 3);
    archived.archived_at = Some(4);
    assert!(list.upsert(archived));
    assert!(!list.contains(&id(1)));
    assert!(!list.remove(&id(9)));
    list.clear();
    assert!(list.is_empty());
}

fn model(
    list: &SessionList,
    query: &str,
    loading: bool,
    current: Option<&systemprompt_engine::store::SessionId>,
    statuses: &HashMap<systemprompt_engine::store::SessionId, RunStatus>,
) -> SidebarModel {
    let expanded = HashSet::new();
    sidebar_model(
        SidebarInput {
            list,
            query,
            loading,
            today: today(),
            expanded: &expanded,
            current,
            statuses,
        },
        day_of,
    )
}

#[test]
fn the_model_is_loading_while_the_project_reads() {
    let list = SessionList::default();
    assert_eq!(
        model(&list, "", true, None, &HashMap::new()),
        SidebarModel::Empty(EmptyList::Loading)
    );
}

#[test]
fn the_model_is_empty_or_unmatched_once_read() {
    let mut list = SessionList::default();
    assert_eq!(
        model(&list, "", false, None, &HashMap::new()),
        SidebarModel::Empty(EmptyList::NoSessions)
    );
    list.upsert(session(1, "alpha", NOW));
    assert_eq!(
        model(&list, "beta", false, None, &HashMap::new()),
        SidebarModel::Empty(EmptyList::NoMatches)
    );
}

#[test]
fn rows_carry_title_selection_and_busy() {
    let mut list = SessionList::default();
    list.replace(
        vec![session(1, " ", NOW), session(2, "named", NOW)],
        Vec::new(),
    );
    let statuses = HashMap::from([(id(1), RunStatus::Busy), (id(2), RunStatus::Idle)]);
    let current = id(2);
    let SidebarModel::Rows(rows) = model(&list, "", false, Some(&current), &statuses) else {
        panic!("expected rows");
    };
    assert_eq!(rows[0], SidebarRow::Header(DayBucket::Today));
    assert_eq!(
        rows[1],
        SidebarRow::Session(SessionEntry {
            id: id(2),
            title: Some("named".to_owned()),
            depth: 0,
            has_children: false,
            expanded: false,
            selected: true,
            busy: false,
            last_activity: Some(NOW),
            notice: None,
            mode: None,
        })
    );
    let SidebarRow::Session(untitled) = &rows[2] else {
        panic!("expected a session");
    };
    assert_eq!(untitled.title, None);
    assert!(untitled.busy);
    assert!(!untitled.selected);
}
