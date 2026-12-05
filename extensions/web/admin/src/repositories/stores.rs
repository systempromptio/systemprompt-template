//! The per-area repository handles, each holding the pool and, where the
//! area reads core, the shared [`CoreRepositories`] bundle.

use std::sync::Arc;

use sqlx::PgPool;

use super::CoreRepositories;

#[derive(Clone, Debug)]
pub struct AclRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct AnalysisRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct AnalyticsRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct BridgeRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct ConfigRepository {
    pub(super) pool: PgPool,
    #[cfg(feature = "gateway")]
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct DashboardRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct DevicesRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[cfg(feature = "gateway")]
#[derive(Clone, Debug)]
pub struct GatewayPoliciesRepository {
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct GatewayRoutesRepository {
    pub(super) pool: PgPool,
}
#[derive(Clone, Debug)]
pub struct GovernanceRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct GovernanceChainRepository {
    pub(super) pool: PgPool,
}
#[derive(Clone, Debug)]
pub struct GroupsRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct JobsRepository {
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct LifecycleRepository {
    pub(super) pool: PgPool,
}
#[derive(Clone, Debug)]
pub struct MarketplaceRepository {
    pub(super) pool: PgPool,
}
#[cfg(feature = "mcp")]
#[derive(Clone, Debug)]
pub struct McpRepository {
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct OverviewRepository {
    #[cfg(feature = "gateway")]
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct PeopleUsageRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct ProjectsRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[cfg(feature = "gateway")]
#[derive(Clone, Debug)]
pub struct ReportsRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct RolesRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct ScopeRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct SecretsRepository {
    pub(super) pool: PgPool,
}
#[derive(Clone, Debug)]
pub struct SyncRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[cfg(feature = "gateway")]
#[derive(Clone, Debug)]
pub struct TracesRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
#[derive(Clone, Debug)]
pub struct UsersRepository {
    pub(super) pool: PgPool,
    pub(super) core: Arc<CoreRepositories>,
}
