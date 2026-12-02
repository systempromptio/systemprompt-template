//! Per-tab loading for the user detail page.
//!
//! Every function here loads exactly one tab. A failed read degrades to an
//! empty panel rather than taking the page down: the header already answers
//! "who is this account", which is most of why the page was opened.

use crate::env::AdminEnv;

use systemprompt::identifiers::UserId;

use crate::repositories;
use crate::repositories::AdminRepositories;
#[cfg(feature = "agents")]
use crate::repositories::analytics::conversation_rows::ConversationFilter;
#[cfg(feature = "agents")]
use crate::repositories::analytics::conversation_rows::{ConversationRow, ConversationTotals};
#[cfg(feature = "agents")]
use crate::repositories::analytics::conversations::{HistoryFilter, HistoryItem};
#[cfg(feature = "gateway")]
use crate::repositories::users::enrolment::UserCommitRow;
use crate::repositories::users::enrolment::UserDeviceRow;
use crate::repositories::users::sessions::SigninSessionRow;

// Why: how many commits the Usage tab lists before deferring to the sessions
// pages.
#[cfg(feature = "gateway")]
pub(super) const COMMIT_LIMIT: i64 = 20;

// Why: how many sign-in sessions one page of the Sessions tab carries.
pub(super) const SESSION_PAGE_SIZE: i64 = 50;

// Why: how many conversations one page of the Conversations tab carries.
#[cfg(feature = "agents")]
pub(super) const CONVERSATION_PAGE_SIZE: i64 = 25;

// Why: one page of this account's conversations, plus the unpaged total.
#[cfg(feature = "agents")]
pub(super) struct UserConversationsData {
    pub items: Vec<HistoryItem>,
    pub total: i64,
}

// Why: the same query the two conversation listings run, with the scope pinned
// to this one account — so a conversation reads the same here as it does under
// AI activity, and a fix to the listing reaches all three surfaces at once.
#[cfg(feature = "agents")]
pub(super) async fn load_conversations(
    repos: &AdminRepositories,
    user_id: &UserId,
    page: i64,
) -> UserConversationsData {
    let scope = [user_id.as_str().to_owned()];
    match repos
        .analytics
        .list_history_items(
            HistoryFilter {
                scope_user_ids: Some(&scope),
                search: None,
                include_side_calls: false,
                since: None,
                until: None,
            },
            CONVERSATION_PAGE_SIZE,
            page * CONVERSATION_PAGE_SIZE,
        )
        .await
    {
        Ok((items, total)) => UserConversationsData { items, total },
        Err(e) => {
            tracing::warn!(error = %e, "user detail: conversations unavailable");
            UserConversationsData {
                items: Vec::new(),
                total: 0,
            }
        },
    }
}

pub(super) struct IdentityData {
    pub roles: Vec<String>,
    pub adfs_groups: Vec<String>,
    pub identities: Vec<repositories::users::federated::LinkedIdentityRow>,
    pub share_token_version: i32,
    pub manual_roles_valid_until: Option<chrono::DateTime<chrono::Utc>>,
}

pub(super) async fn load_identity(
    repos: &AdminRepositories,
    user_id: &UserId,
    roles: &[String],
) -> IdentityData {
    let (adfs, identities, share, until) = tokio::join!(
        repos.groups.list_source_ad_groups(user_id),
        repos.users.list_linked_identities(user_id),
        repos.users.find_share_token_version(user_id),
        repos.users.find_manual_roles_valid_until(user_id),
    );
    IdentityData {
        roles: roles.to_vec(),
        adfs_groups: warn_empty(adfs, "AD groups"),
        identities: warn_empty(identities, "federated identities"),
        share_token_version: share.unwrap_or_default().unwrap_or(0),
        manual_roles_valid_until: until
            .inspect_err(|e| tracing::warn!(error = %e, "user detail: role expiry unavailable"))
            .unwrap_or_default(),
    }
}

pub(super) struct MembershipData {
    pub groups: Vec<crate::handlers::ssr::types::MembershipChoiceView>,
    pub projects: Vec<crate::handlers::ssr::types::MembershipChoiceView>,
    pub defaults: Option<repositories::scope::defaults::ScopeDefaults>,
}

pub(super) async fn load_membership(repos: &AdminRepositories, user_id: &UserId) -> MembershipData {
    let (groups, projects, defaults) = tokio::join!(
        super::super::scope_data::group_choices(repos, user_id),
        super::super::scope_data::project_choices(repos, user_id),
        repos.scope.find_scope_defaults(user_id),
    );
    MembershipData {
        groups,
        projects,
        defaults: defaults
            .inspect_err(|e| tracing::warn!(error = %e, "user detail: scope defaults unavailable"))
            .unwrap_or_default(),
    }
}

pub(super) struct AccessData {
    pub overview: super::access_overview::AccessOverview,
    pub rules_available: bool,
    pub matrix: Option<repositories::users::access_control::UserMatrix>,
    pub rules: Vec<crate::types::access_control::AccessControlRule>,
}

// Why: the same catalogue and the same resolver the group Access tab and the
// enforcement webhook use, so a cell here is the decision the gateway makes.
// The rule list is read a second time to find this person's own rule per
// entity, which the resolved matrix reports only as "decided by user".
pub(super) async fn load_access(
    env: &AdminEnv,
    repos: &AdminRepositories,
    user_id: &UserId,
) -> AccessData {
    let overview = super::access_overview::load(env, repos, user_id).await;
    let services_path = crate::handlers::shared::get_services_path(env);
    let sections = crate::handlers::access_control::build_matrix_sections(env, &services_path);
    let (matrix, rules) = tokio::join!(
        repos.users.resolve_user_matrix(env, user_id, sections),
        repos.users.list_all_rules(),
    );
    AccessData {
        overview,
        rules_available: rules.is_ok(),
        matrix: matrix
            .inspect_err(|e| tracing::warn!(error = %e, "user detail: access matrix failed"))
            .ok()
            .flatten(),
        rules: warn_empty(rules, "access rules"),
    }
}

pub(super) async fn load_devices(
    repos: &AdminRepositories,
    user_id: &UserId,
) -> Vec<UserDeviceRow> {
    warn_empty(repos.users.list_user_devices(user_id).await, "devices")
}

pub(super) async fn load_sessions(
    repos: &AdminRepositories,
    user_id: &UserId,
) -> Vec<SigninSessionRow> {
    warn_empty(
        repos.users.list_signin_sessions(user_id).await,
        "sign-in sessions",
    )
}

#[cfg(feature = "gateway")]
pub(super) struct UserUsageData {
    pub summary: repositories::users::usage::UserGatewayUsage,
    pub models: Vec<repositories::users::usage::ModelShare>,
    #[cfg(feature = "agents")]
    pub conversations: ConversationUsage,
    pub commits: Vec<UserCommitRow>,
}

#[cfg(feature = "agents")]
pub(super) struct ConversationUsage {
    pub latest: Option<ConversationRow>,
    pub totals: ConversationTotals,
}


// Why: no project filter — this is the admin's view of one named account, so
// the project scoping that guards the cross-user list has nothing to add and
// would only hide rows from an admin who asked for them by id.
#[cfg(feature = "gateway")]
pub(super) async fn load_usage(repos: &AdminRepositories, user_id: &UserId) -> UserUsageData {
    let (summary, models, commits) = tokio::join!(
        repos.users.get_ai_request_summary(user_id),
        repos.users.list_top_models(user_id, None, 10),
        repos.users.list_user_commits(user_id, COMMIT_LIMIT),
    );
    UserUsageData {
        summary: summary
            .inspect_err(|e| tracing::warn!(error = %e, "user detail: usage summary failed"))
            .unwrap_or_default(),
        models: warn_empty(models, "top models"),
        #[cfg(feature = "agents")]
        conversations: load_conversation_usage(repos, user_id).await,
        commits: warn_empty(commits, "commits"),
    }
}

#[cfg(feature = "agents")]
async fn load_conversation_usage(repos: &AdminRepositories, user_id: &UserId) -> ConversationUsage {
    let filter = ConversationFilter {
        user_id: Some(user_id.clone()),
        include_side_calls: true,
        since: None,
        until: None,
        ..ConversationFilter::default()
    };
    let (latest, totals) = tokio::join!(
        repos.analytics.find_latest_conversation(user_id),
        repos.analytics.get_conversation_totals(&filter),
    );
    ConversationUsage {
        latest: latest
            .inspect_err(|e| tracing::warn!(error = %e, "user detail: latest conversation failed"))
            .unwrap_or_default(),
        totals: totals
            .inspect_err(|e| tracing::warn!(error = %e, "user detail: conversation totals failed"))
            .unwrap_or_default(),
    }
}

fn warn_empty<T, E: std::fmt::Display>(res: Result<Vec<T>, E>, what: &'static str) -> Vec<T> {
    res.inspect_err(|e| tracing::warn!(error = %e, panel = what, "user detail: panel unavailable"))
        .unwrap_or_default()
}

pub(super) struct Headline {
    pub(super) profile: Option<repositories::users::queries::UserAccessProfile>,
    #[cfg(feature = "gateway")]
    pub(super) summary: repositories::users::usage::UserGatewayUsage,
    pub(super) defaults: Option<repositories::scope::defaults::ScopeDefaults>,
}

// Why: the three headline reads are independent and each degrades to an
// empty panel on its own rather than failing the page.
pub(super) async fn load_headline(repos: &AdminRepositories, user_id: &UserId) -> Headline {
    let (profile, defaults) = tokio::join!(
        repos.users.find_user_access_profile(user_id),
        repos.scope.find_scope_defaults(user_id),
    );
    Headline {
        profile: profile
            .inspect_err(|e| tracing::warn!(error = %e, "user detail: access profile unavailable"))
            .ok()
            .flatten(),
        #[cfg(feature = "gateway")]
        summary: repos
            .users
            .get_ai_request_summary(user_id)
            .await
            .inspect_err(|e| tracing::warn!(error = %e, "user detail: request summary unavailable"))
            .unwrap_or_default(),
        defaults: defaults
            .inspect_err(|e| tracing::warn!(error = %e, "user detail: scope defaults unavailable"))
            .ok()
            .flatten(),
    }
}
