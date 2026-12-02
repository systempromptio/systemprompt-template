//! Groups: the people container the directory maps AD groups onto, and the
//! subject marketplace entitlement is bound to.
//!
//! A group's membership has two sources that never overwrite each other —
//! `adfs` rows are replaced wholesale at every sign-in, `manual` rows are
//! what an admin added by hand — so a member row carries the set of sources
//! that put it there rather than a single one.

use crate::ids::GroupId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use systemprompt::identifiers::{MarketplaceId, UserId};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GroupRecord {
    pub id: GroupId,
    pub name: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub source: String,
}

/// A container's thirty-day gateway figures, as its members' requests add up.
#[cfg(feature = "gateway")]
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, FromRow)]
pub struct Usage30d {
    pub active_members_30d: i64,
    pub requests_30d: i64,
    pub cost_30d_microdollars: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GroupSummary {
    pub id: GroupId,
    pub name: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub member_count: i64,
    pub project_count: i64,
    #[cfg(feature = "gateway")]
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub usage: Usage30d,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
/// One member of a group or a project, with where the membership came from.
pub struct MemberRow {
    pub user_id: UserId,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub sources: Vec<String>,
    pub source_ad_groups: Vec<String>,
    // Why: the manual row's expiry, or None for an open-ended membership. A
    // directory row never carries one — the directory decides its own end.
    pub valid_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GroupAdMappingRow {
    pub ad_group: String,
    pub group_id: GroupId,
    pub source: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateGroupRequest {
    pub id: GroupId,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateGroupRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AddGroupMemberRequest {
    pub user_id: UserId,
    #[serde(default)]
    pub valid_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AddAdMappingRequest {
    pub ad_group: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SetGroupMarketplacesRequest {
    pub marketplace_ids: Vec<MarketplaceId>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct GroupUsageSummary {
    pub requests: i64,
    pub tokens: i64,
    pub cost_microdollars: i64,
    pub active_users: i64,
}

/// Per-group user counts and activity, for the access-control overview.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GroupStats {
    pub group_id: GroupId,
    pub user_count: i64,
    pub active_count: i64,
    pub total_events: i64,
    pub active_24h: i64,
}
