//! One public connection model for browser accounts and every enrolled bridge.

use super::connector_oauth::{Provider, VerificationReport};
use crate::error::{AdminError, AdminResult};
use crate::repositories::users::connector_accounts as repo;
use chrono::Utc;
use serde::Serialize;
use systemprompt::identifiers::UserId;
use systemprompt::manifest::services::ServicesConfig;
use systemprompt::models::auth::Permission;

#[cfg(feature = "mcp")]
pub(crate) use super::connector_probe::probe_session_connection;
use crate::repositories::AdminRepositories;

#[derive(Debug, Clone, Serialize)]
pub struct Connection {
    pub provider: String,
    pub display_name: String,
    pub requires_auth: bool,
    // Why: the connection is the caller's own signed-in session checked
    // against the server's `oauth.scopes`, not a grant they can connect or
    // disconnect. The card and the bridge render it as a live check.
    pub session_attested: bool,
    pub configured: bool,
    pub entitled: bool,
    pub status: String,
    pub auth_method: Option<String>,
    pub account_id: Option<String>,
    pub account_name: Option<String>,
    pub resource_id: Option<String>,
    pub resource_name: Option<String>,
    pub error_code: Option<String>,
    pub verified_at: Option<String>,
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectionSnapshot {
    pub version: u32,
    pub user_id: UserId,
    pub revision: i64,
    pub connections: Vec<Connection>,
    // Why: only a probe response carries a report; the bridge reads the same
    // snapshot and ignores the field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification: Option<VerificationReport>,
}

pub(super) struct Entitlement {
    pub(super) active: bool,
    pub(super) roles: Vec<String>,
}

// Why: `oauth.scopes` on a service is the permission tier its calls demand;
// the admin tier is the manage roles, the user tier is any active account.
pub(super) fn scopes_granted(roles: &[String], scopes: &[Permission]) -> bool {
    scopes.iter().all(|scope| match scope {
        Permission::Admin => crate::types::roles_grant_manage(roles),
        Permission::User | Permission::Anonymous => true,
        _ => false,
    })
}

pub(super) async fn load_entitlement(
    repos: &AdminRepositories,
    user: &UserId,
) -> AdminResult<Entitlement> {
    let identity = repos
        .users
        .find_identity_envelope(user)
        .await?
        .ok_or_else(|| AdminError::Unauthorized("Account unavailable".into()))?;
    Ok(Entitlement {
        active: identity.status == "active",
        roles: identity.roles,
    })
}

impl Entitlement {
    // Why: a session-attested server lists the scopes; every other provider
    // is open to any active account.
    fn permits(&self, services: &ServicesConfig, provider: &Provider) -> bool {
        self.active
            && provider
                .session_scopes(services)
                .is_none_or(|scopes| scopes_granted(&self.roles, scopes))
    }
}

#[cfg(feature = "mcp")]
fn not_entitled_message(services: &ServicesConfig, provider: &Provider) -> &'static str {
    if provider.is_session_attested(services) {
        "This connector is not open to your account"
    } else {
        "An active account is required to connect providers"
    }
}

#[cfg(feature = "mcp")]
pub(crate) async fn require_entitlement(
    repos: &AdminRepositories,
    services: &ServicesConfig,
    user: &UserId,
    provider: Provider,
) -> AdminResult<()> {
    let entitlement = load_entitlement(repos, user).await?;
    if !entitlement.active {
        return Err(AdminError::Forbidden(
            "An active account is required to connect providers".into(),
        ));
    }
    if !entitlement.permits(services, &provider) {
        return Err(AdminError::Forbidden(
            not_entitled_message(services, &provider).into(),
        ));
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct ConnectionState<'a> {
    status: &'a str,
    configured: bool,
    entitled: bool,
}

fn actions_for(
    services: &ServicesConfig,
    provider: &Provider,
    row: Option<&repo::ProviderConnection>,
    state: ConnectionState<'_>,
) -> Vec<String> {
    let ConnectionState {
        status,
        configured,
        entitled,
    } = state;
    let mut actions = Vec::new();
    if configured && entitled && provider.is_session_attested(services) {
        actions.push("test".into());
    } else if configured && entitled && provider.requires_auth(services) {
        actions.push(
            if status == "connected" {
                "reconnect"
            } else {
                "connect"
            }
            .into(),
        );
        if row.is_some_and(|r| r.auth_method.is_some()) {
            actions.push("test".into());
        }
        if matches!(provider, Provider::Atlassian | Provider::Github) {
            actions.push("manual_token".into());
        }
    }
    if row.is_some_and(|r| r.auth_method.is_some()) {
        actions.push("disconnect".into());
    }
    actions
}

fn describe(
    services: &ServicesConfig,
    provider: &Provider,
    row: Option<&repo::ProviderConnection>,
    entitlement: &Entitlement,
) -> Connection {
    let configured = provider.configured(services);
    let entitled = entitlement.permits(services, provider);
    let session_attested = provider.is_session_attested(services);
    let status = if configured && !provider.requires_auth(services) {
        "no_auth_required"
    } else if configured && session_attested {
        if entitled {
            "connected"
        } else {
            "not_connected"
        }
    } else if configured {
        row.map_or("not_connected", |r| r.status.as_str())
    } else {
        "not_configured"
    };
    Connection {
        provider: provider.slug().into(),
        display_name: provider.display_name(services),
        requires_auth: provider.requires_auth(services),
        session_attested,
        configured,
        entitled,
        status: status.into(),
        auth_method: if session_attested {
            Some("session".into())
        } else {
            row.and_then(|r| r.auth_method.clone())
        },
        account_id: row.and_then(|r| r.account_id.clone()),
        account_name: row.and_then(|r| r.account_name.clone()),
        resource_id: row.and_then(|r| r.resource_id.clone()),
        resource_name: row.and_then(|r| r.resource_name.clone()),
        error_code: row.and_then(|r| r.error_code.clone()),
        // Why: the attestation is this request's own session check, so its
        // verification time is now; the bridge and the readiness gate read
        // `verified_at` alike for every connector.
        verified_at: if session_attested && entitled {
            Some(Utc::now().to_rfc3339())
        } else {
            row.and_then(|r| r.verified_at.map(|t| t.to_rfc3339()))
        },
        actions: actions_for(
            services,
            provider,
            row,
            ConnectionState {
                status,
                configured,
                entitled,
            },
        ),
    }
}

pub async fn get_connections(
    repos: &AdminRepositories,
    services: &ServicesConfig,
    user: &UserId,
) -> AdminResult<ConnectionSnapshot> {
    let rows = repos.users.list_accounts(user).await?;
    let entitlement = load_entitlement(repos, user).await?;
    let mut ids = services
        .mcp_servers
        .iter()
        .filter(|(_, s)| s.enabled)
        .map(|(id, _)| id.clone())
        .collect::<std::collections::BTreeSet<_>>();
    ids.extend(
        rows.iter()
            .filter(|r| r.auth_method.is_some())
            .map(|r| r.provider.clone()),
    );
    let mut connections = Vec::new();
    for id in ids {
        let provider = Provider::try_from(id).map_err(AdminError::BadRequest)?;
        let row = rows.iter().find(|r| r.provider == provider.slug());
        connections.push(describe(services, &provider, row, &entitlement));
    }
    Ok(ConnectionSnapshot {
        version: 1,
        user_id: user.clone(),
        revision: rows.iter().map(|r| r.revision).max().unwrap_or(0),
        connections,
        verification: None,
    })
}
