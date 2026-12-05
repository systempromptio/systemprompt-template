//! The paged, sorted, filtered user roster behind `/admin/users`.
//!
//! The roster is assembled per request: core's user store gives the people,
//! the template's group, project and console-activity tables are read for
//! those ids in one statement, core's session and AI request ledgers give the
//! two other "last seen" terms and the thirty-day spend, and the filters, the
//! sort and the page are applied here over the joined rows, so the KPI chips
//! and the table share one predicate.
//!
//! "Unassigned" is a filter here, not a group: `user_groups_of` already
//! synthesises an `unassigned` row for an account no `group_members` row
//! covers, so the filter matches that derived id as well as a genuinely empty
//! membership.

use std::cmp::Ordering;
#[cfg(feature = "agents")]
use std::collections::HashMap;

use crate::repositories::{RepoError, UsersRepository};

mod members;
mod stats;


#[cfg(feature = "gateway")]
pub use stats::RosterSpend;
pub use stats::RosterStats;

use chrono::{DateTime, Utc};
use serde::Serialize;
use systemprompt::identifiers::{ContextId, Email, UserId};

use crate::repositories::scope::SubjectScope;

// Why: how many rows a roster page carries unless the reader asks for another
// size.
pub const DEFAULT_PAGE_SIZE: i64 = 50;

// Why: the window every cost and request figure on the roster is measured over.
#[cfg(feature = "gateway")]
pub const WINDOW_DAYS: i32 = 30;

/// One roster row: who they are, what they belong to, what they spent.
#[derive(Debug, Clone, Serialize)]
pub struct RosterRow {
    pub user_id: UserId,
    pub display_name: Option<String>,
    pub email: Option<Email>,
    pub roles: Vec<String>,
    pub group_ids: Vec<String>,
    pub project_ids: Vec<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    // Why: `None` is "never seen", not "seen when they joined" — the wasted-seat
    // question the roster exists to answer needs those two apart. It is the
    // latest of gateway traffic, session activity, and console activity —
    // the same three terms `stats.rs` uses for the inactive-30d chip.
    pub last_active: Option<DateTime<Utc>>,
    // Why: "gateway" | "session" | "console" — which of the three terms won.
    pub last_active_source: Option<String>,
    // Why: the conversation of the user's latest turn, so the row can link to
    // what they were last doing rather than to a bare timestamp.
    pub last_context_id: Option<ContextId>,
    #[cfg(feature = "gateway")]
    pub requests: i64,
    #[cfg(feature = "gateway")]
    pub tokens: i64,
    #[cfg(feature = "gateway")]
    pub cost_microdollars: i64,
}

/// The chips above the roster. Each one is a `WHERE` arm, not a saved search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RosterFilter {
    None,
    Unassigned,
    NoRole,
    Inactive30d,
}

impl RosterFilter {
    #[must_use]
    pub fn parse_filter(raw: Option<&str>) -> Self {
        match raw.unwrap_or_default() {
            "unassigned" => Self::Unassigned,
            "no-role" => Self::NoRole,
            "inactive-30d" => Self::Inactive30d,
            _ => Self::None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Unassigned => "unassigned",
            Self::NoRole => "no-role",
            Self::Inactive30d => "inactive-30d",
        }
    }
}

/// Which column the roster is ordered by. Parsed from `?sort=`, so an unknown
/// value falls back to the default rather than erroring the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RosterSort {
    pub column: &'static str,
    pub descending: bool,
}

impl RosterSort {
    // Why: every column the header row offers, in table order.
    #[cfg(feature = "gateway")]
    pub const COLUMNS: &'static [&'static str] = &[
        "name", "email", "roles", "groups", "projects", "seen", "cost", "requests", "status",
    ];
    #[cfg(not(feature = "gateway"))]
    pub const COLUMNS: &'static [&'static str] = &[
        "name", "email", "roles", "groups", "projects", "seen", "status",
    ];

    // Why: spend first where there is spend to read; otherwise recency.
    #[cfg(feature = "gateway")]
    pub const DEFAULT_COLUMN: &'static str = "cost";
    #[cfg(not(feature = "gateway"))]
    pub const DEFAULT_COLUMN: &'static str = "seen";

    #[must_use]
    pub fn parse_sort(column: Option<&str>, direction: Option<&str>) -> Self {
        let column = column
            .and_then(|c| Self::COLUMNS.iter().copied().find(|known| *known == c))
            .unwrap_or(Self::DEFAULT_COLUMN);
        Self {
            column,
            descending: direction.unwrap_or("desc") != "asc",
        }
    }
}

impl Default for RosterSort {
    fn default() -> Self {
        Self {
            column: Self::DEFAULT_COLUMN,
            descending: true,
        }
    }
}

/// What the roster asks for: which people, narrowed how, ordered how, which
/// page.
#[derive(Debug, Clone)]
pub struct RosterQuery {
    pub filter: RosterFilter,
    pub role: Option<String>,
    pub search: Option<String>,
    pub sort: RosterSort,
    pub limit: i64,
    pub offset: i64,
}

fn compare(a: &RosterRow, b: &RosterRow, column: &str) -> Ordering {
    let name = |r: &RosterRow| {
        r.display_name
            .clone()
            .unwrap_or_else(|| r.user_id.to_string())
            .to_lowercase()
    };
    let email = |r: &RosterRow| {
        r.email
            .as_ref()
            .map(|e| e.as_str().to_lowercase())
            .unwrap_or_default()
    };
    match column {
        "name" => name(a).cmp(&name(b)),
        "email" => email(a).cmp(&email(b)),
        "roles" => a.roles.len().cmp(&b.roles.len()),
        "groups" => a.group_ids.len().cmp(&b.group_ids.len()),
        "projects" => a.project_ids.len().cmp(&b.project_ids.len()),
        "seen" => a.last_active.cmp(&b.last_active),
        #[cfg(feature = "gateway")]
        "cost" => a.cost_microdollars.cmp(&b.cost_microdollars),
        #[cfg(feature = "gateway")]
        "requests" => a.requests.cmp(&b.requests),
        "status" => a.is_active.cmp(&b.is_active),
        _ => Ordering::Equal,
    }
}

impl UsersRepository {
    pub async fn list_users_paged(
        &self,
        scope: &SubjectScope,
        query: &RosterQuery,
    ) -> Result<(Vec<RosterRow>, i64), RepoError> {
        let mut rows: Vec<RosterRow> = self
            .list_members(scope)
            .await?
            .into_iter()
            .filter(|m| m.admits(query))
            .map(|m| m.row)
            .collect();
        let column = query.sort.column;
        rows.sort_by(|a, b| {
            let ord = if column == "seen" {
                match (a.last_active, b.last_active) {
                    (Some(x), Some(y)) if query.sort.descending => y.cmp(&x),
                    (Some(x), Some(y)) => x.cmp(&y),
                    (None, None) => Ordering::Equal,
                    (None, Some(_)) if query.sort.descending => Ordering::Greater,
                    (Some(_), None) if query.sort.descending => Ordering::Less,
                    (None, Some(_)) => Ordering::Less,
                    (Some(_), None) => Ordering::Greater,
                }
            } else if query.sort.descending {
                compare(b, a, column)
            } else {
                compare(a, b, column)
            };
            ord.then_with(|| a.user_id.as_str().cmp(b.user_id.as_str()))
        });
        let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
        let roster: Vec<RosterRow> = rows
            .into_iter()
            .skip(usize::try_from(query.offset.max(0)).unwrap_or(usize::MAX))
            .take(usize::try_from(query.limit.max(0)).unwrap_or(usize::MAX))
            .collect();
        #[cfg(feature = "agents")]
        let roster = self.with_last_contexts(roster).await?;
        Ok((roster, total))
    }

    // Why: the conversation of each row's latest turn lives in the agents
    // member's conversation record, so a build without agents leaves it unset.
    #[cfg(feature = "agents")]
    async fn with_last_contexts(
        &self,
        mut roster: Vec<RosterRow>,
    ) -> Result<Vec<RosterRow>, RepoError> {
        let ids: Vec<String> = roster
            .iter()
            .map(|r| r.user_id.as_str().to_owned())
            .collect();
        let latest: HashMap<String, String> = sqlx::query!(
            r#"SELECT DISTINCT ON (cr.user_id) cr.user_id AS "user_id!", cr.context_id AS "context_id!"
           FROM conversation_requests cr
           WHERE cr.user_id = ANY($1) AND cr.effective_kind = 'turn'
           ORDER BY cr.user_id, cr.created_at DESC, cr.id DESC"#,
            &ids,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.user_id, r.context_id))
        .collect();
        for row in &mut roster {
            row.last_context_id = latest
                .get(row.user_id.as_str())
                .and_then(|c| ContextId::try_new(c.as_str()).ok());
        }
        Ok(roster)
    }
}
