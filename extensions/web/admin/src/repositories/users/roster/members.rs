//! The roster's member rows: core's user store joined to the template's
//! group, project and activity tables and core's session and request ledgers.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt::identifiers::{Email, UserId};
use systemprompt::users::UserStatus;

#[cfg(feature = "gateway")]
use super::WINDOW_DAYS;
use super::{RosterFilter, RosterQuery, RosterRow};
use crate::repositories::scope::SubjectScope;
use crate::repositories::{RepoError, UsersRepository, display_name};

#[derive(Debug)]
struct MemberFacts {
    user_id: UserId,
    group_ids: Vec<String>,
    project_ids: Vec<String>,
    grouped: bool,
    last_console: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub(super) struct Member {
    pub row: RosterRow,
    pub search_text: String,
    pub grouped: bool,
    pub last_request: Option<DateTime<Utc>>,
    pub last_session: Option<DateTime<Utc>>,
    pub last_console: Option<DateTime<Utc>>,
}

pub(super) fn no_role(roles: &[String]) -> bool {
    roles.iter().all(|r| r == "user" || r == "anonymous")
}

pub(super) fn inactive_30d(last: Option<DateTime<Utc>>) -> bool {
    last.is_none_or(|t| t < Utc::now() - chrono::Duration::days(30))
}

impl Member {
    pub(super) fn admits(&self, query: &RosterQuery) -> bool {
        let filter = match query.filter {
            RosterFilter::None => true,
            RosterFilter::Unassigned => {
                self.row.group_ids.is_empty()
                    || self.row.group_ids.iter().any(|g| g == "unassigned")
            },
            RosterFilter::NoRole => no_role(&self.row.roles),
            RosterFilter::Inactive30d => inactive_30d(self.row.last_active),
        };
        filter
            && query
                .role
                .as_ref()
                .is_none_or(|r| self.row.roles.contains(r))
            && query
                .search
                .as_ref()
                .is_none_or(|s| self.search_text.contains(&s.to_lowercase()))
    }
}

impl UsersRepository {
    pub(super) async fn list_members(
        &self,
        scope: &SubjectScope,
    ) -> Result<Vec<Member>, RepoError> {
        let users = self.list_scoped_people(scope).await?;
        let ids: Vec<UserId> = users.iter().map(|u| u.id.clone()).collect();
        let mut facts = self.member_facts(&ids).await?;
        let sessions: HashMap<UserId, DateTime<Utc>> = self
            .core
            .users
            .list_last_session_activity(Some(&ids))
            .await?
            .into_iter()
            .map(|s| (s.user_id, s.last_activity_at))
            .collect();
        #[cfg(feature = "gateway")]
        let (last_requests, spend) = self.member_requests(&ids).await?;
        Ok(users
            .into_iter()
            .map(|u| {
                let fact = facts.remove(&u.id);
                let last_console = fact.as_ref().and_then(|f| f.last_console);
                let last_session = sessions.get(&u.id).copied();
                #[cfg(feature = "gateway")]
                let last_request = last_requests.get(u.id.as_str()).copied().flatten();
                #[cfg(not(feature = "gateway"))]
                let last_request: Option<DateTime<Utc>> = None;
                let last_active = last_request.max(last_session).max(last_console);
                let last_active_source = last_active.map(|t| {
                    if last_request == Some(t) {
                        "gateway"
                    } else if last_session == Some(t) {
                        "session"
                    } else {
                        "console"
                    }
                    .to_owned()
                });
                let name = display_name(&u);
                #[cfg(feature = "gateway")]
                let usage = spend.get(u.id.as_str());
                Member {
                    search_text: format!("{name} {} {}", u.email, u.id).to_lowercase(),
                    grouped: fact.as_ref().is_some_and(|f| f.grouped),
                    last_request,
                    last_session,
                    last_console,
                    row: RosterRow {
                        display_name: Some(name),
                        email: Email::try_new(u.email.clone()).ok(),
                        is_active: u.status == UserStatus::Active,
                        created_at: u.created_at,
                        group_ids: fact
                            .as_ref()
                            .map(|f| f.group_ids.clone())
                            .unwrap_or_default(),
                        project_ids: fact.map(|f| f.project_ids).unwrap_or_default(),
                        last_active,
                        last_active_source,
                        last_context_id: None,
                        #[cfg(feature = "gateway")]
                        requests: usage.map_or(0, |s| s.requests),
                        #[cfg(feature = "gateway")]
                        tokens: usage.map_or(0, |s| s.total_tokens),
                        #[cfg(feature = "gateway")]
                        cost_microdollars: usage.map_or(0, |s| s.cost_microdollars),
                        user_id: u.id,
                        roles: u.roles,
                    },
                }
            })
            .collect())
    }

    async fn member_facts(
        &self,
        ids: &[UserId],
    ) -> Result<HashMap<UserId, MemberFacts>, RepoError> {
        let raw: Vec<String> = ids.iter().map(ToString::to_string).collect();
        Ok(sqlx::query_as!(
            MemberFacts,
            r#"SELECT u.id AS "user_id!: UserId",
                  COALESCE((SELECT array_agg(DISTINCT ug.group_id) FROM user_groups_of($1) ug
                             WHERE ug.user_id = u.id), ARRAY[]::TEXT[]) AS "group_ids!: Vec<String>",
                  COALESCE((SELECT array_agg(DISTINCT pm.project_id) FROM project_members pm
                             WHERE pm.user_id = u.id), ARRAY[]::TEXT[]) AS "project_ids!: Vec<String>",
                  EXISTS (SELECT 1 FROM group_members gm WHERE gm.user_id = u.id) AS "grouped!",
                  (SELECT MAX(ua.created_at) FROM user_activity ua WHERE ua.user_id = u.id) AS last_console
             FROM UNNEST($1::TEXT[]) AS u(id)"#,
            &raw,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|f| (f.user_id.clone(), f))
        .collect())
    }

    #[cfg(feature = "gateway")]
    async fn member_requests(
        &self,
        ids: &[UserId],
    ) -> Result<
        (
            HashMap<String, Option<DateTime<Utc>>>,
            HashMap<String, systemprompt::ai::repository::AiRequestAggregate>,
        ),
        RepoError,
    > {
        use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
        let limit = i64::try_from(ids.len()).unwrap_or(i64::MAX);
        let lifetime = AiRequestFilter {
            user_ids: Some(ids.to_vec()),
            ..AiRequestFilter::default()
        };
        let last = self
            .core
            .requests
            .aggregate(&lifetime, Some(AiRequestDimension::User), None, limit)
            .await?
            .into_iter()
            .map(|a| (a.key, a.last_at))
            .collect();
        let window = AiRequestFilter {
            since: Some(Utc::now() - chrono::Duration::days(i64::from(WINDOW_DAYS))),
            ..lifetime
        };
        let spend = self
            .core
            .requests
            .aggregate(&window, Some(AiRequestDimension::User), None, limit)
            .await?
            .into_iter()
            .map(|a| (a.key.clone(), a))
            .collect();
        Ok((last, spend))
    }
}
