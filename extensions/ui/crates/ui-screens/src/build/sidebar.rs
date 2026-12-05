//! The sidebar's session list over the engine store's sessions.
//!
//! The sidebar model is built from it; the model itself is
//! `systemprompt_screens::sidebar`. A root is listed when it or a child
//! matches the search, a hit on a child opens its parent, and
//! `SessionList::upsert` removes an archived session. `sidebar_model`'s
//! `day_of` turns an update time into the surface's local day, so grouping
//! follows the user's time zone.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::SessionId;
use systemprompt_models::session::Session;
pub use systemprompt_screens::sidebar::{
    DayBucket, EmptyList, RowNotice, SessionEntry, SessionRow, SidebarModel, SidebarRow, bucket,
    empty_list,
};

/// The open project's sessions.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionList {
    roots: Vec<Session>,
    children: HashMap<SessionId, Vec<Session>>,
}

impl SessionList {
    pub fn replace(&mut self, roots: Vec<Session>, children: Vec<Session>) {
        self.clear();
        for session in roots.into_iter().chain(children) {
            self.upsert(session);
        }
    }

    pub fn clear(&mut self) {
        self.roots.clear();
        self.children.clear();
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    #[must_use]
    pub fn roots(&self) -> &[Session] {
        &self.roots
    }

    #[must_use]
    pub fn children(&self, parent: &SessionId) -> &[Session] {
        self.children
            .get(parent)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    #[must_use]
    pub fn get(&self, id: &SessionId) -> Option<&Session> {
        self.roots
            .iter()
            .chain(self.children.values().flatten())
            .find(|session| &session.id == id)
    }

    #[must_use]
    pub fn contains(&self, id: &SessionId) -> bool {
        self.get(id).is_some()
    }

    pub fn upsert(&mut self, session: Session) -> bool {
        if session.is_archived() {
            return self.remove(&session.id);
        }
        let list = match &session.parent_id {
            Some(parent) => self.children.entry(parent.clone()).or_default(),
            None => &mut self.roots,
        };
        if let Some(existing) = list.iter_mut().find(|existing| existing.id == session.id) {
            if *existing == session {
                return false;
            }
            *existing = session;
        } else {
            list.push(session);
        }
        list.sort_by(|a, b| {
            b.updated_at
                .cmp(&a.updated_at)
                .then_with(|| b.id.cmp(&a.id))
        });
        true
    }

    pub fn remove(&mut self, id: &SessionId) -> bool {
        let before = self.roots.len();
        self.roots.retain(|session| &session.id != id);
        let mut changed = self.roots.len() != before;
        changed |= self.children.remove(id).is_some();
        for list in self.children.values_mut() {
            let count = list.len();
            list.retain(|session| &session.id != id);
            changed |= list.len() != count;
        }
        changed
    }

    #[must_use]
    pub fn rows(
        &self,
        query: &str,
        today: NaiveDate,
        expanded: &HashSet<SessionId>,
        day_of: impl Fn(i64) -> NaiveDate,
    ) -> Vec<SessionRow> {
        let needle = query.trim().to_lowercase();
        let matches =
            |session: &Session| needle.is_empty() || session.title.to_lowercase().contains(&needle);
        let mut rows = Vec::new();
        let mut current = None;
        for root in &self.roots {
            let children = self.children(&root.id);
            let child_hits: Vec<&Session> =
                children.iter().filter(|child| matches(child)).collect();
            if !matches(root) && child_hits.is_empty() {
                continue;
            }
            let group = bucket(today, day_of(root.updated_at));
            if current != Some(group) {
                rows.push(SessionRow::Header(group));
                current = Some(group);
            }
            let open =
                expanded.contains(&root.id) || (!needle.is_empty() && !child_hits.is_empty());
            rows.push(SessionRow::Session {
                id: root.id.clone(),
                depth: 0,
                has_children: !children.is_empty(),
                expanded: open,
            });
            if open {
                let shown: Vec<&Session> = if needle.is_empty() {
                    children.iter().collect()
                } else {
                    child_hits
                };
                rows.extend(shown.into_iter().map(|child| SessionRow::Session {
                    id: child.id.clone(),
                    depth: 1,
                    has_children: false,
                    expanded: false,
                }));
            }
        }
        rows
    }
}

/// What the sidebar reads, from the list and the state around it.
#[derive(Debug, Clone, Copy)]
pub struct SidebarInput<'a> {
    pub list: &'a SessionList,
    pub query: &'a str,
    pub loading: bool,
    pub today: NaiveDate,
    pub expanded: &'a HashSet<SessionId>,
    pub current: Option<&'a SessionId>,
    pub statuses: &'a HashMap<SessionId, RunStatus>,
}

#[must_use]
pub fn sidebar_model(input: SidebarInput<'_>, day_of: impl Fn(i64) -> NaiveDate) -> SidebarModel {
    let rows = input
        .list
        .rows(input.query, input.today, input.expanded, day_of);
    if rows.is_empty() {
        return SidebarModel::Empty(empty_list(input.loading, input.query));
    }
    SidebarModel::Rows(
        rows.into_iter()
            .map(|row| match row {
                SessionRow::Header(day) => SidebarRow::Header(day),
                SessionRow::Session {
                    id,
                    depth,
                    has_children,
                    expanded,
                } => SidebarRow::Session(SessionEntry {
                    title: input
                        .list
                        .get(&id)
                        .map(|session| session.title.trim())
                        .filter(|title| !title.is_empty())
                        .map(str::to_owned),
                    last_activity: input.list.get(&id).map(|session| session.updated_at),
                    notice: None,
                    mode: None,
                    selected: input.current == Some(&id),
                    busy: input
                        .statuses
                        .get(&id)
                        .is_some_and(|status| !matches!(status, RunStatus::Idle)),
                    id,
                    depth,
                    has_children,
                    expanded,
                }),
            })
            .collect(),
    )
}
