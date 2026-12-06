//! The core repositories the admin plane reads through, and the error its
//! repositories return once a read crosses into core.
//!
//! Tables core owns are never queried here: each area repository holds this
//! bundle and asks the owning core repository, joining the typed rows to the
//! template's own tables in Rust.

use std::sync::Arc;

use sqlx::PgPool;
use systemprompt::database::{Database, DbPool};
use systemprompt::governance::authz::AccessControlRepository;
use systemprompt::security::authz::AdminAuthority;

use systemprompt::users::UserAdminReadsService;

mod people;
#[cfg(feature = "gateway")]
mod scope_usage;
#[cfg(feature = "gateway")]
pub(crate) use scope_usage::usage_30d_by_scope;

pub(crate) use people::attach_member_identity;
pub use people::display_name;

/// The core repositories, built once per
/// [`crate::repositories::AdminRepositories`].
#[derive(Debug)]
pub struct CoreRepositories {
    pub users: systemprompt::users::UserRepository,
    admin_reads: UserAdminReadsService,
    console_authority: AdminAuthority,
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
            admin_reads: UserAdminReadsService::new(Arc::new(
                systemprompt::users::UserRepository::new(&db),
            )),
            console_authority: AdminAuthority::__from_system(),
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
