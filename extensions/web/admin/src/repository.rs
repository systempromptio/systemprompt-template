//! The core repositories the admin plane reads through, and the error its
//! repositories return once a read crosses into core.
//!
//! Tables core owns are never queried here: each area repository holds this
//! bundle and asks the owning core repository, joining the typed rows to the
//! template's own tables in Rust.

use std::collections::HashMap;
use std::sync::Arc;

use sqlx::PgPool;
use systemprompt::database::{Database, DbPool};
use systemprompt::governance::authz::AccessControlRepository;

use systemprompt::identifiers::UserId;
use systemprompt::models::auth::UserRole;
use systemprompt::users::User;

/// The core repositories, built once per
/// [`crate::repositories::AdminRepositories`].
#[derive(Debug)]
pub struct CoreRepositories {
    pub users: systemprompt::users::UserRepository,
    pub sessions: systemprompt::users::SessionRepository,
    pub oauth: systemprompt::oauth::repository::OAuthRepository,
    pub bridge_sessions: systemprompt::oauth::repository::BridgeSessionRepository,
    pub access: AccessControlRepository,
    pub decisions: systemprompt::governance::authz::DecisionAnalyticsRepository,
    #[cfg(feature = "gateway")]
    pub requests: systemprompt::ai::repository::AiRequestAnalyticsRepository,
    #[cfg(feature = "gateway")]
    pub ai_requests: systemprompt::ai::repository::AiRequestRepository,
    #[cfg(feature = "gateway")]
    pub safety: systemprompt::ai::repository::AiSafetyFindingRepository,
    #[cfg(feature = "mcp")]
    pub tools: systemprompt::mcp::repository::ToolExecutionAnalyticsRepository,
    #[cfg(feature = "mcp")]
    pub ledger: systemprompt::mcp::repository::ToolCallLedgerRepository,
    #[cfg(feature = "mcp")]
    pub mcp_sessions: systemprompt::mcp::repository::McpSessionRepository,
    pub engagement: systemprompt::analytics::repository::EngagementRepository,
    pub overview: systemprompt::analytics::repository::OverviewAnalyticsRepository,
    #[cfg(feature = "content")]
    pub content: systemprompt::content::repository::ContentRepository,
    #[cfg(feature = "mcp")]
    pub managed: systemprompt::marketplace::managed::ManagedRepository,
    pub jobs: systemprompt::scheduler::JobRepository,
    pub outbox: systemprompt::events::services::durable::OutboxConsumer,
    pub approvals: systemprompt::governance::policy::approval::ApprovalRepository,
    pub governance: systemprompt::governance::authz::GovernanceDecisionRepository,
    #[cfg(feature = "gateway")]
    pub gateway_policies: systemprompt::ai::repository::AiGatewayPolicyRepository,
    #[cfg(feature = "gateway")]
    pub quota_buckets: systemprompt::ai::repository::AiQuotaBucketRepository,
    #[cfg(feature = "gateway")]
    pub quota_usage: systemprompt::ai::repository::QuotaUsageRepository,
    #[cfg(feature = "gateway")]
    pub payloads: systemprompt::ai::repository::AiRequestPayloadRepository,
    #[cfg(feature = "mcp")]
    pub artifacts: systemprompt::mcp::repository::McpArtifactRepository,
    #[cfg(feature = "mcp")]
    pub artifact_findings: systemprompt::mcp::repository::ArtifactFindingRepository,
    #[cfg(feature = "mcp")]
    pub artifact_payloads: systemprompt::mcp::repository::ArtifactPayloadRepository,
    #[cfg(feature = "mcp")]
    pub tool_usage: systemprompt::mcp::repository::ToolUsageRepository,
    #[cfg(feature = "agents")]
    pub contexts: systemprompt::agent::repository::ContextRepository,
}

impl CoreRepositories {
    pub(crate) fn new(pool: &PgPool) -> Self {
        let db: DbPool = Arc::new(Database::from_pools(Arc::new(pool.clone()), None));
        let shared = Arc::new(pool.clone());
        Self {
            users: systemprompt::users::UserRepository::new(&db),
            sessions: systemprompt::users::SessionRepository::new(&db),
            // Why: core's constructor takes the at-rest pepper, which only the
            // code-hashing reads use; the admin plane lists and consumes codes by
            // user and inserts codes it hashed itself, so the pepper is never read.
            oauth: systemprompt::oauth::repository::OAuthRepository::new(&db, Arc::from("")),
            bridge_sessions: systemprompt::oauth::repository::BridgeSessionRepository::new(&db),
            access: AccessControlRepository::new(&db),
            decisions: systemprompt::governance::authz::DecisionAnalyticsRepository::from_pool(
                Arc::clone(&shared),
            ),
            #[cfg(feature = "gateway")]
            requests: systemprompt::ai::repository::AiRequestAnalyticsRepository::new(&db),
            #[cfg(feature = "gateway")]
            ai_requests: systemprompt::ai::repository::AiRequestRepository::new(&db),
            #[cfg(feature = "gateway")]
            safety: systemprompt::ai::repository::AiSafetyFindingRepository::new(&db),
            #[cfg(feature = "mcp")]
            tools: systemprompt::mcp::repository::ToolExecutionAnalyticsRepository::new(&db),
            #[cfg(feature = "mcp")]
            ledger: systemprompt::mcp::repository::ToolCallLedgerRepository::new(&db),
            #[cfg(feature = "mcp")]
            mcp_sessions: systemprompt::mcp::repository::McpSessionRepository::new(&db),
            engagement: systemprompt::analytics::repository::EngagementRepository::new(&db),
            overview: systemprompt::analytics::repository::OverviewAnalyticsRepository::new(&db),
            #[cfg(feature = "content")]
            content: systemprompt::content::repository::ContentRepository::new(&db),
            #[cfg(feature = "mcp")]
            managed: systemprompt::marketplace::managed::ManagedRepository::new(&db),
            jobs: systemprompt::scheduler::JobRepository::new(&db),
            outbox: systemprompt::events::services::durable::OutboxConsumer::new(pool.clone()),
            approvals: systemprompt::governance::policy::approval::ApprovalRepository::new(
                pool.clone(),
            ),
            governance: systemprompt::governance::authz::GovernanceDecisionRepository::from_pool(
                Arc::clone(&shared),
            ),
            #[cfg(feature = "gateway")]
            gateway_policies: systemprompt::ai::repository::AiGatewayPolicyRepository::new(&db),
            #[cfg(feature = "gateway")]
            quota_buckets: systemprompt::ai::repository::AiQuotaBucketRepository::new(&db),
            #[cfg(feature = "gateway")]
            quota_usage: systemprompt::ai::repository::QuotaUsageRepository::new(&db),
            #[cfg(feature = "gateway")]
            payloads: systemprompt::ai::repository::AiRequestPayloadRepository::new(&db),
            #[cfg(feature = "mcp")]
            artifacts: systemprompt::mcp::repository::McpArtifactRepository::new(&db),
            #[cfg(feature = "mcp")]
            artifact_findings: systemprompt::mcp::repository::ArtifactFindingRepository::new(&db),
            #[cfg(feature = "mcp")]
            artifact_payloads: systemprompt::mcp::repository::ArtifactPayloadRepository::new(&db),
            #[cfg(feature = "mcp")]
            tool_usage: systemprompt::mcp::repository::ToolUsageRepository::new(&db),
            #[cfg(feature = "agents")]
            contexts: systemprompt::agent::repository::ContextRepository::new(&db),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Users(#[from] systemprompt::users::UserError),
    #[error(transparent)]
    Oauth(#[from] systemprompt::oauth::OauthError),
    #[error(transparent)]
    Authz(#[from] systemprompt::governance::authz::AuthzError),
    #[error(transparent)]
    Core(#[from] systemprompt::traits::RepositoryError),
    #[error(transparent)]
    Scheduler(#[from] systemprompt::scheduler::SchedulerError),
    #[cfg(feature = "mcp")]
    #[error(transparent)]
    Mcp(#[from] systemprompt::mcp::McpDomainError),
    #[error(transparent)]
    Analytics(#[from] systemprompt::analytics::AnalyticsError),
    #[error(transparent)]
    Subject(#[from] crate::authz::SubjectError),
    #[cfg(feature = "mcp")]
    #[error(transparent)]
    Managed(#[from] systemprompt::marketplace::managed::ManagedError),
    #[error("background task failed")]
    Join(#[from] tokio::task::JoinError),
    #[error("invalid user status")]
    InvalidStatus(#[from] systemprompt::models::errors::ParseEnumError),
}

impl From<RepoError> for crate::error::AdminError {
    fn from(value: RepoError) -> Self {
        match value {
            RepoError::Database(source) => Self::Database(source),
            RepoError::Core(source) => Self::from(source),
            #[cfg(feature = "mcp")]
            RepoError::Managed(source) => Self::from(source),
            RepoError::InvalidStatus(source) => Self::UnprocessableInput {
                context: "user status",
                source: Box::new(source),
            },
            other => Self::internal(other),
        }
    }
}

impl From<RepoError> for crate::jobs::JobError {
    fn from(value: RepoError) -> Self {
        Self::Provider(systemprompt::traits::ProviderError::Internal(Box::new(
            value,
        )))
    }
}

// Why: a scope's thirty-day gateway figures are its members' requests summed;
// `members` pairs each scope id with one member user id.
#[cfg(feature = "gateway")]
pub(crate) async fn usage_30d_by_scope(
    core: &CoreRepositories,
    members: Vec<(String, String)>,
) -> Result<HashMap<String, crate::types::Usage30d>, RepoError> {
    use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
    let mut ids: Vec<UserId> = members.iter().map(|(_, u)| UserId::new(u)).collect();
    ids.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    ids.dedup();
    let filter = AiRequestFilter {
        since: Some(chrono::Utc::now() - chrono::Duration::days(30)),
        user_ids: Some(ids),
        ..AiRequestFilter::default()
    };
    let by_user: HashMap<String, (i64, i64)> = core
        .requests
        .aggregate(&filter, Some(AiRequestDimension::User), None, 100_000)
        .await?
        .into_iter()
        .map(|g| (g.key, (g.requests, g.cost_microdollars)))
        .collect();
    let mut usage: HashMap<String, crate::types::Usage30d> = HashMap::new();
    for (scope, user) in members {
        let Some(&(requests, cost)) = by_user.get(&user) else {
            continue;
        };
        let entry = usage.entry(scope).or_insert(crate::types::Usage30d {
            active_members_30d: 0,
            requests_30d: 0,
            cost_30d_microdollars: 0,
        });
        entry.active_members_30d += 1;
        entry.requests_30d += requests;
        entry.cost_30d_microdollars += cost;
    }
    Ok(usage)
}

// Why: a membership listing names only people the user store still holds,
// ordered by display name (unnamed last), then id.
pub(crate) async fn attach_member_identity<T>(
    core: &CoreRepositories,
    rows: &mut Vec<T>,
    id: impl Fn(&T) -> &UserId,
    fill: impl Fn(&mut T, &User),
) -> Result<(), RepoError> {
    let ids: Vec<UserId> = rows.iter().map(|r| id(r).clone()).collect();
    let users = core.users_by_id(&ids).await?;
    rows.retain(|r| users.contains_key(id(r)));
    for row in rows.iter_mut() {
        if let Some(user) = users.get(id(row)) {
            fill(row, user);
        }
    }
    rows.sort_by(|a, b| {
        let name = |r: &T| users.get(id(r)).and_then(|u| u.display_name.clone());
        match (name(a), name(b)) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
        .then_with(|| id(a).as_str().cmp(id(b).as_str()))
    });
    Ok(())
}

#[must_use]
pub fn display_name(user: &User) -> String {
    user.display_name
        .clone()
        .or_else(|| user.full_name.clone())
        .unwrap_or_else(|| user.name.clone())
}

impl CoreRepositories {
    pub async fn users_by_id(&self, ids: &[UserId]) -> Result<HashMap<UserId, User>, RepoError> {
        Ok(self
            .users
            .find_by_ids(ids)
            .await?
            .into_iter()
            .map(|u| (u.id.clone(), u))
            .collect())
    }

    // Why: the people the console lists: core's non-deleted, non-anonymous users,
    // less the placeholder accounts anonymous sessions mint.
    pub async fn people(&self) -> Result<HashMap<UserId, User>, RepoError> {
        Ok(self
            .users
            .list_all()
            .await?
            .into_iter()
            .filter(|u| !u.email.ends_with("@anonymous.local"))
            .map(|u| (u.id.clone(), u))
            .collect())
    }

    // Why: `user_groups_of` derives `unassigned` from the people passed in,
    // because core owns the users table: its non-anonymous users, or those of
    // `among` that are.
    pub async fn person_ids(&self, among: Option<&[UserId]>) -> Result<Vec<String>, RepoError> {
        let users = match among {
            Some(ids) => self.users.find_by_ids(ids).await?,
            None => self.users.list_all().await?,
        };
        Ok(users
            .into_iter()
            .filter(|u| !u.has_role(UserRole::Anonymous))
            .map(|u| u.id.to_string())
            .collect())
    }

    pub async fn user_names(&self, ids: &[UserId]) -> Result<HashMap<UserId, String>, RepoError> {
        Ok(self
            .users
            .find_by_ids(ids)
            .await?
            .into_iter()
            .map(|u| (u.id, u.name))
            .collect())
    }

    pub async fn display_names(
        &self,
        ids: &[UserId],
    ) -> Result<HashMap<UserId, String>, RepoError> {
        Ok(self
            .users
            .find_by_ids(ids)
            .await?
            .iter()
            .map(|u| (u.id.clone(), display_name(u)))
            .collect())
    }
}
