//! Data access for the admin surface: one repository per domain module,
//! bundled in [`AdminRepositories`].

use std::sync::Arc;

use sqlx::PgPool;
use systemprompt::governance::authz::AccessControlRepository;

pub mod access_control;
pub mod analysis;
pub mod analytics;
pub mod bridge;
pub mod config;
pub mod dashboard;
pub(crate) mod dashboard_read;
pub mod devices;
pub mod external_agents;
#[cfg(feature = "gateway")]
pub mod gateway_policies;
pub mod gateway_routes;
pub mod governance;
pub mod governance_chain;
pub mod groups;
pub mod jobs;
pub mod lifecycle;
pub mod marketplace;
pub mod mcp;
pub mod observability;
pub mod overview;
pub mod people_usage;
pub mod projects;
#[cfg(feature = "gateway")]
pub mod reports;
pub mod roles;
pub mod scope;
pub mod secrets;
pub mod sync;
#[cfg(feature = "gateway")]
pub mod traces;
pub mod users;

/// Every admin repository, built once over one pool at a router's composition
/// root and injected as route state.
#[derive(Clone, Debug)]
pub struct AdminRepositories {
    pub access_rules: AccessControlRepository,
    pub access_control: AclRepository,
    pub analysis: AnalysisRepository,
    pub analytics: AnalyticsRepository,
    pub bridge: BridgeRepository,
    pub config: ConfigRepository,
    pub dashboard: DashboardRepository,
    pub devices: DevicesRepository,
    #[cfg(feature = "gateway")]
    pub gateway_policies: GatewayPoliciesRepository,
    pub gateway_routes: GatewayRoutesRepository,
    pub governance: GovernanceRepository,
    pub governance_chain: GovernanceChainRepository,
    pub groups: GroupsRepository,
    pub jobs: JobsRepository,
    pub lifecycle: LifecycleRepository,
    pub marketplace: MarketplaceRepository,
    #[cfg(feature = "mcp")]
    pub mcp: McpRepository,
    pub overview: OverviewRepository,
    pub people_usage: PeopleUsageRepository,
    pub projects: ProjectsRepository,
    #[cfg(feature = "gateway")]
    pub reports: ReportsRepository,
    pub roles: RolesRepository,
    pub scope: ScopeRepository,
    pub secrets: SecretsRepository,
    pub sync: SyncRepository,
    #[cfg(feature = "gateway")]
    pub traces: TracesRepository,
    pub users: UsersRepository,
}

impl AdminRepositories {
    pub fn new(pool: &PgPool) -> Self {
        Self {
            access_rules: AccessControlRepository::from_pool(Arc::new(pool.clone())),
            access_control: AclRepository { pool: pool.clone() },
            analysis: AnalysisRepository { pool: pool.clone() },
            analytics: AnalyticsRepository { pool: pool.clone() },
            bridge: BridgeRepository { pool: pool.clone() },
            config: ConfigRepository { pool: pool.clone() },
            dashboard: DashboardRepository { pool: pool.clone() },
            devices: DevicesRepository { pool: pool.clone() },
            #[cfg(feature = "gateway")]
            gateway_policies: GatewayPoliciesRepository { pool: pool.clone() },
            gateway_routes: GatewayRoutesRepository { pool: pool.clone() },
            governance: GovernanceRepository { pool: pool.clone() },
            governance_chain: GovernanceChainRepository { pool: pool.clone() },
            groups: GroupsRepository { pool: pool.clone() },
            jobs: JobsRepository { pool: pool.clone() },
            lifecycle: LifecycleRepository { pool: pool.clone() },
            marketplace: MarketplaceRepository { pool: pool.clone() },
            #[cfg(feature = "mcp")]
            mcp: McpRepository { pool: pool.clone() },
            overview: OverviewRepository { pool: pool.clone() },
            people_usage: PeopleUsageRepository { pool: pool.clone() },
            projects: ProjectsRepository { pool: pool.clone() },
            #[cfg(feature = "gateway")]
            reports: ReportsRepository { pool: pool.clone() },
            roles: RolesRepository { pool: pool.clone() },
            scope: ScopeRepository { pool: pool.clone() },
            secrets: SecretsRepository { pool: pool.clone() },
            sync: SyncRepository { pool: pool.clone() },
            #[cfg(feature = "gateway")]
            traces: TracesRepository { pool: pool.clone() },
            users: UsersRepository { pool: pool.clone() },
        }
    }
}

#[derive(Clone, Debug)]
pub struct AclRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct AnalysisRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct AnalyticsRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct BridgeRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct ConfigRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct DashboardRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct DevicesRepository {
    pool: PgPool,
}

#[cfg(feature = "gateway")]
#[derive(Clone, Debug)]
pub struct GatewayPoliciesRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct GatewayRoutesRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct GovernanceRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct GovernanceChainRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct GroupsRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct JobsRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct LifecycleRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct MarketplaceRepository {
    pool: PgPool,
}

#[cfg(feature = "mcp")]
#[derive(Clone, Debug)]
pub struct McpRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct OverviewRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct PeopleUsageRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct ProjectsRepository {
    pool: PgPool,
}

#[cfg(feature = "gateway")]
#[derive(Clone, Debug)]
pub struct ReportsRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct RolesRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct ScopeRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct SecretsRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct SyncRepository {
    pool: PgPool,
}

#[cfg(feature = "gateway")]
#[derive(Clone, Debug)]
pub struct TracesRepository {
    pool: PgPool,
}

#[derive(Clone, Debug)]
pub struct UsersRepository {
    pool: PgPool,
}
