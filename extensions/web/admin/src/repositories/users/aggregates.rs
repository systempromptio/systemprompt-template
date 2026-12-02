//! Cross-user aggregates used by the user-management views: marketplace
//! overrides and per-user skill / device counts.

use systemprompt::identifiers::UserId;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserManagementAggregate {
    pub user_id: UserId,
    pub group_ids: Vec<String>,
    pub assigned_skills_count: i64,
    pub devices_count: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserMarketplaceOverride {
    pub user_id: UserId,
    // Why: polymorphic entity reference (gateway_route/mcp_server), no single typed-ID equivalent
    pub entity_id: String,
    pub access: String,
}
