//! Data access for the admin surface: one repository per domain module,
//! bundled in [`AdminRepositories`].

use std::sync::Arc;

use sqlx::PgPool;
use systemprompt::governance::authz::AccessControlRepository;

pub(crate) use crate::repository::attach_member_identity;
#[cfg(feature = "gateway")]
pub(crate) use crate::repository::usage_30d_by_scope;
pub use crate::repository::{CoreRepositories, RepoError, display_name};
#[cfg(feature = "mcp")]
pub use stores::McpRepository;
pub use stores::{
    AclRepository, AnalysisRepository, AnalyticsRepository, BridgeRepository, ConfigRepository,
    DashboardRepository, DevicesRepository, GatewayRoutesRepository, GovernanceChainRepository,
    GovernanceRepository, GroupsRepository, JobsRepository, LifecycleRepository,
    MarketplaceRepository, OverviewRepository, PeopleUsageRepository, ProjectsRepository,
    RolesRepository, ScopeRepository, SecretsRepository, SyncRepository, UsersRepository,
};
#[cfg(feature = "gateway")]
pub use stores::{GatewayPoliciesRepository, ReportsRepository, TracesRepository};

mod stores;

pub mod access_control;
pub mod analysis;
pub mod analytics;
pub mod bridge;
pub mod config;
pub mod dashboard;
pub(crate) mod dashboard_read;
pub mod devices;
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
    #[expect(
        clippy::too_many_lines,
        reason = "one field initialiser per admin repository"
    )]
    pub fn new(pool: &PgPool) -> Self {
        let core = Arc::new(CoreRepositories::new(pool));
        Self {
            access_rules: core.access.clone(),
            access_control: AclRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            analysis: AnalysisRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            analytics: AnalyticsRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            bridge: BridgeRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            config: ConfigRepository {
                pool: pool.clone(),
                #[cfg(feature = "gateway")]
                core: Arc::clone(&core),
            },
            dashboard: DashboardRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            devices: DevicesRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            #[cfg(feature = "gateway")]
            gateway_policies: GatewayPoliciesRepository {
                core: Arc::clone(&core),
            },
            gateway_routes: GatewayRoutesRepository { pool: pool.clone() },
            governance: GovernanceRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            governance_chain: GovernanceChainRepository { pool: pool.clone() },
            groups: GroupsRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            jobs: JobsRepository {
                core: Arc::clone(&core),
            },
            lifecycle: LifecycleRepository { pool: pool.clone() },
            marketplace: MarketplaceRepository { pool: pool.clone() },
            #[cfg(feature = "mcp")]
            mcp: McpRepository {
                core: Arc::clone(&core),
            },
            overview: OverviewRepository {
                #[cfg(feature = "gateway")]
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            people_usage: PeopleUsageRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            projects: ProjectsRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            #[cfg(feature = "gateway")]
            reports: ReportsRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            roles: RolesRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            scope: ScopeRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            secrets: SecretsRepository { pool: pool.clone() },
            sync: SyncRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            #[cfg(feature = "gateway")]
            traces: TracesRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
            users: UsersRepository {
                pool: pool.clone(),
                core: Arc::clone(&core),
            },
        }
    }
}
