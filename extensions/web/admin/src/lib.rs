//! Admin extension for the Enterprise Demo template.
//!
//! Wires the admin dashboard, governance webhooks, bridge plane, and
//! supporting services onto [`repositories::AdminRepositories`], built once
//! per router over the pool it is given. Public surface is grouped by
//! concern:
//!
//! - [`admin_router`] — the SSR dashboard (auth-gated; admin-only and
//!   authenticated-read routes are layered together).
//! - [`hooks_webhook_router`] — the four governance webhooks called by gateway
//!   / MCP / Claude Code (`/hooks/track`, `/hooks/govern`, `/govern/authz`,
//!   statusline/transcript ingest).
//! - [`hook_host`] — the host a hook call names and the execution source its
//!   tool results are recorded under.
//! - [`secrets_router`], [`share_manifest_router`] — per-plugin secret
//!   resolution and public manifest sharing.
//!
//! [`repositories`] owns every `sqlx` call; handlers/services never touch
//! the DB directly. Errors normalise on `error::MarketplaceError` via the
//! `MarketplaceError` re-export in [`systemprompt_web_shared`].

use crate::repositories::AdminRepositories;

pub mod activity;
pub mod assets;
pub mod audit_event_bus;
pub mod authz;
pub mod dashboard;
pub mod env;
pub mod error;
pub mod event_hub;
pub(crate) mod export;
pub mod gateway_entitlement;
#[cfg(feature = "gateway")]
pub mod gateway_safety;
pub(crate) mod handlers;
pub mod hook_host;
pub mod jobs;
mod marketplace_context;
#[cfg(feature = "mcp")]
pub mod marketplace_filter;
mod middleware;
pub mod numeric;
pub mod repositories;
mod routes;
pub(crate) mod services;
pub mod sso;
pub mod templates;
pub mod types;
pub mod util;

use std::sync::Arc;

use axum::routing::{get, post};
use axum::{Extension, Router, middleware as axum_middleware};
use sqlx::PgPool;

pub use handlers::ssr::SignInOptions;
pub use routes::{AdminSsrShell, admin_ssr_router, bridge_auth_ssr_router};
pub use services::connector_oauth;
pub use sso::adfs::{
    ACS_PATH as ADFS_ACS_PATH, AdfsConfig, AdfsError, AdfsProvider, AssertionClaims,
    ENTITY_ID_PATH as ADFS_ENTITY_ID_PATH, METADATA_PATH as ADFS_METADATA_PATH,
    group_matches_pattern,
};
pub use types::{
    CreateUserRequest, MarketplaceContext, UserContext, UserSummary, UserUsageEvent,
    roles_grant_console,
};

pub mod test_support {
    #[cfg(feature = "mcp")]
    pub use crate::handlers::catalog::mcp::status_of;
    #[cfg(feature = "mcp")]
    pub use crate::handlers::catalog::sorting::{
        direction, matches, preserved_search, sort_headers,
    };
    #[cfg(feature = "agents")]
    pub use crate::handlers::hooks_track::ai_context::build_full_context;
    #[cfg(feature = "agents")]
    pub use crate::handlers::hooks_track::ai_summary::build_request_context;
    #[cfg(feature = "agents")]
    pub use crate::handlers::hooks_track::ai_summary_types::{
        SessionAnalysis, session_analysis_schema, validate_analysis,
    };
    #[cfg(feature = "agents")]
    pub use crate::handlers::hooks_track::commits::{
        ParsedCommit, is_commit_command, parse_commit_stdout, response_stdout,
    };
    #[cfg(feature = "agents")]
    pub use crate::handlers::hooks_track::loc::{LocDelta, compute_loc_delta};
    #[cfg(feature = "agents")]
    pub use crate::handlers::hooks_track::session_summary::GeneratedSessionSummary;
    #[cfg(feature = "agents")]
    pub use crate::handlers::ssr::analysis::marketplace_versions::diff::{
        Change, ManifestDiff, SkillChange, diff as manifest_diff,
    };
    pub use crate::handlers::ssr::analysis::time::{
        parse as parse_window_bound, render as render_window_bound,
    };
    #[cfg(feature = "agents")]
    pub use crate::handlers::ssr::analysis::{SkillRef, parse_skill_key};
    #[cfg(feature = "mcp")]
    pub use crate::handlers::ssr::ssr_connectors_cards::{
        ConnectorCardView, card as connector_card,
    };
    #[cfg(feature = "agents")]
    pub use crate::handlers::ssr::ssr_history::command_name as history_command_name;
    #[cfg(feature = "agents")]
    pub use crate::handlers::ssr::transcript_view::{
        ConversationView, EmptyReason, ParsedAssistant, SideCallRowView, SideCallsView, StepView,
        ThreadView, ToolChipView, ToolUseMarker, TranscriptMetaView, TranscriptOptions,
        TranscriptRequestIds, TurnView, build_conversation, meta_view, parse_assistant, preview,
        short_id, strip_system_reminders, tidy_lines, transcript_request_ids,
    };
    pub use crate::handlers::ssr::types::table::{ColumnPriority, SortColumn, SortHeaderView};
    pub use crate::repositories::analysis::inventory_index::MarketplaceAudience;
    pub use crate::services::connector_accounts::{
        Connection, ConnectionSnapshot, get_connections,
    };
    pub use crate::services::connector_readiness::NotReady;
}

pub fn hooks_webhook_router(
    pool: &PgPool,
    users: Arc<dyn systemprompt::traits::UserProvider>,
) -> Router {
    let routes = Router::new()
        .route("/hooks/govern", post(handlers::govern_tool_use))
        .route("/hooks/decisions", get(handlers::list_governance_decisions))
        .route("/govern/authz", post(handlers::govern_authz))
        .route("/hooks/statusline", post(handlers::track_statusline_event));
    #[cfg(feature = "agents")]
    let routes = routes
        .route("/hooks/transcript", post(handlers::track_transcript_event))
        .route(
            "/hooks/track",
            post(handlers::hooks_track::handle_hook_track),
        )
        .layer(Extension(None::<Arc<systemprompt::ai::AiService>>));
    routes
        .layer(Extension(event_hub::EventHub::default()))
        .layer(Extension(users))
        .with_state(Arc::new(AdminRepositories::new(pool)))
}

// Why: the desktop bridge's identity endpoint. Mounted under `/api/public` and
// authenticated by the caller's own bridge token, not by the admin session
// cookie — the bridge has no cookie jar.
pub fn bridge_identity_router(pool: &PgPool) -> Router {
    Router::new()
        .route(
            "/bridge/whoami",
            get(handlers::bridge_whoami::bridge_whoami_handler),
        )
        .with_state(Arc::new(AdminRepositories::new(pool)))
}

pub fn session_router(pool: &PgPool, use_https: bool) -> Router {
    Router::new()
        .route(
            "/auth/session",
            post(handlers::session_cookie::set_session)
                .delete(handlers::session_cookie::clear_session),
        )
        .with_state(handlers::session_cookie::SessionState {
            repos: Arc::new(AdminRepositories::new(pool)),
            secure: handlers::session_cookie::CookieSecure(use_https),
        })
}

pub fn share_manifest_router(pool: &PgPool) -> Router {
    Router::new()
        .route(
            "/share/manifest/{token}",
            get(handlers::share::public_manifest_handler),
        )
        .with_state(Arc::new(AdminRepositories::new(pool)))
}

pub fn secrets_router(pool: &PgPool) -> Router {
    Router::new()
        .route(
            "/api/v1/secrets/{plugin_id}/token",
            post(handlers::secrets::create_resolution_token_handler),
        )
        .route(
            "/api/v1/secrets/{plugin_id}/resolve",
            get(handlers::secrets::resolve_secrets_handler),
        )
        .route(
            "/admin/api/secrets/{plugin_id}/audit",
            get(handlers::secrets::audit_log_handler),
        )
        .route(
            "/admin/api/secrets/{plugin_id}/rotate",
            post(handlers::secrets::rotate_handler),
        )
        .with_state(Arc::new(AdminRepositories::new(pool)))
}

pub fn admin_router(
    db: &systemprompt::database::DbPool,
    read_pool: &PgPool,
    write_pool: &Arc<PgPool>,
    owner: systemprompt::identifiers::UserId,
) -> Router {
    let reads = Arc::new(AdminRepositories::new(read_pool));
    let writes = Arc::new(AdminRepositories::new(write_pool));
    let admin_only = routes::build_admin_only_routes(db, &reads, &writes, owner);
    let auth_reads = routes::build_auth_read_routes(&reads);
    let self_service = routes::build_self_service_routes(&writes);

    admin_only
        .merge(auth_reads)
        .merge(self_service)
        .layer(axum_middleware::from_fn(
            middleware::require_auth_middleware,
        ))
        .layer(axum_middleware::from_fn_with_state(
            reads,
            middleware::user_context_middleware,
        ))
}

#[cfg(feature = "mcp")]
pub fn connector_api_router(pool: &PgPool) -> Router {
    handlers::connector_auth::router(Arc::new(AdminRepositories::new(pool)))
}
