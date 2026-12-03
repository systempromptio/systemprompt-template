//! Signed per-user identity for external MCP servers that trust this instance.
//!
//! An external server whose `external_auth.token_endpoint` names
//! [`accessor_path`] receives, on every proxied call, a short-lived RS256 JWT
//! signed with the instance authority key. It verifies the token against
//! `/.well-known/jwks.json` and reads who is calling; no provider credential
//! and no systemprompt session token ever leaves the gateway.

use crate::error::{AdminError, AdminResult};
use serde::{Deserialize, Serialize};
use systemprompt::identifiers::UserId;
use systemprompt::manifest::ServicesConfig;
use systemprompt::models::auth::TokenAuthority;
use systemprompt::models::mcp::McpServerType;

pub const TOKEN_TTL_SECS: i64 = 300;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct IdentityClaims {
    pub iss: String,
    pub aud: String,
    pub sub: String,
    pub email: String,
    pub name: String,
    pub iat: i64,
    pub exp: i64,
    pub jti: String,
}

#[must_use]
pub fn accessor_path(server: &str) -> String {
    format!("/api/public/identity/{server}/token")
}

// Why: `None` unless the server is enabled, external and names this accessor,
// so the accessor cannot sign for an id that never opted in or is switched off.
#[must_use]
pub fn audience_for(services: &ServicesConfig, server: &str) -> Option<String> {
    let deployment = services.mcp_servers.get(server)?;
    if !deployment.enabled || deployment.server_type != McpServerType::External {
        return None;
    }
    let auth = deployment.external_auth.as_ref()?;
    if auth.token_endpoint != accessor_path(server) {
        return None;
    }
    deployment.endpoint.clone()
}

#[must_use]
pub fn claims(
    issuer: &str,
    audience: &str,
    user: &UserId,
    email: &str,
    name: &str,
) -> IdentityClaims {
    let iat = chrono::Utc::now().timestamp();
    IdentityClaims {
        iss: issuer.to_owned(),
        aud: audience.to_owned(),
        sub: user.as_str().to_owned(),
        email: email.to_owned(),
        name: name.to_owned(),
        iat,
        exp: iat + TOKEN_TTL_SECS,
        jti: uuid::Uuid::new_v4().to_string(),
    }
}

pub fn sign(tokens: &dyn TokenAuthority, claims: &IdentityClaims) -> AdminResult<String> {
    // JSON: the identity claim set is signed as the RS256 payload as-is
    let payload = serde_json::to_value(claims).map_err(AdminError::internal)?;
    tokens.sign_claims(&payload).map_err(AdminError::internal)
}
