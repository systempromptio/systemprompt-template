//! Per-user shareable manifest export.
//!
//! Issuance: admins POST `/admin/users/:id/share-token` to mint a signed token
//! that encodes the `user_id`, the current `users.share_token_version`, and an
//! expiry instant. Rotating the version revokes every previously-issued token;
//! the expiry bounds a token nobody remembered to revoke (REQ-025) — this is
//! the platform's most external-facing credential and it must not be the only
//! one without a clock.
//!
//! Verification: GET `/share/manifest/:token` is **public** (no auth
//! middleware). The token is validated, the version is rechecked against the
//! database, and the user's permissioned catalog is returned as JSON. The
//! filtering reuses `repositories::users::access_control::resolve_user_matrix`.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use base64::Engine;
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use systemprompt::identifiers::UserId;

use crate::error::{AdminError, AdminResult};
use crate::handlers::shared;
use crate::repositories;
use crate::types::UserContext;
use systemprompt_web_shared::HostContext;

// Why: thirty days — long enough that a shared catalog link survives a
// procurement cycle, short enough that a forgotten one dies on its own.
const SHARE_TOKEN_TTL_DAYS: i64 = 30;

fn sign(secret: &[u8], user_id: &UserId, version: i32, expires_unix: i64) -> String {
    let payload = format!("{user_id}:{version}:{expires_unix}");
    let mut padded = [0u8; 64];
    if secret.len() > 64 {
        let mut h = Sha256::new();
        h.update(secret);
        let digest = h.finalize();
        padded[..32].copy_from_slice(&digest);
    } else {
        padded[..secret.len()].copy_from_slice(secret);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= padded[i];
        opad[i] ^= padded[i];
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(payload.as_bytes());
    let inner_digest = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_digest);
    let mac = outer.finalize();

    let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let uid_b64 = b64.encode(user_id.as_str().as_bytes());
    let ver_b64 = b64.encode(version.to_string().as_bytes());
    let exp_b64 = b64.encode(expires_unix.to_string().as_bytes());
    let mut mac_hex = String::with_capacity(mac.len() * 2);
    for b in mac {
        mac_hex.push_str(&format!("{b:02x}"));
    }
    format!("{uid_b64}:{ver_b64}:{exp_b64}:{mac_hex}")
}

// Why: expiry is checked *after* the MAC, so a forged expiry can never buy
// time, and an expired-but-genuine token fails exactly like a tampered one —
// the public endpoint gives an anonymous caller one answer, not three.
fn verify(secret: &[u8], token: &str) -> Option<(UserId, i32)> {
    let parts: Vec<&str> = token.split(':').collect();
    if parts.len() != 4 {
        return None;
    }
    let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let user_id = UserId::new(String::from_utf8(b64.decode(parts[0]).ok()?).ok()?);
    let ver_s = String::from_utf8(b64.decode(parts[1]).ok()?).ok()?;
    let version: i32 = ver_s.parse().ok()?;
    let exp_s = String::from_utf8(b64.decode(parts[2]).ok()?).ok()?;
    let expires_unix: i64 = exp_s.parse().ok()?;
    let expected = sign(secret, &user_id, version, expires_unix);
    if expected.len() != token.len() {
        return None;
    }
    let mut diff = 0u8;
    for (a, b) in expected.bytes().zip(token.bytes()) {
        diff |= a ^ b;
    }
    if diff != 0 {
        return None;
    }
    (chrono::Utc::now().timestamp() < expires_unix).then_some((user_id, version))
}

#[derive(Debug, Serialize)]
struct ShareTokenResponse {
    token: String,
    url: String,
}

pub(crate) async fn issue_share_token_handler(
    Extension(host): Extension<HostContext>,
    Extension(user_ctx): Extension<UserContext>,
    State(pool): State<Arc<PgPool>>,
    Path(target_user_id): Path<String>,
) -> AdminResult<Response> {
    // Why: `admin`, not `is_console`. A share token is a signed bearer for
    // someone else's manifest, so issuing one is credential minting.
    if !user_ctx.is_admin {
        return Err(AdminError::Forbidden("Admin access required".to_owned()));
    }
    let target_user_id = UserId::new(target_user_id);
    let secret = host
        .secrets()
        .manifest_signing_secret_seed()
        .map_err(AdminError::internal)?;
    let version = repositories::users::find_share_token_version(&pool, &target_user_id)
        .await?
        .ok_or_else(|| AdminError::NotFound("User not found".to_owned()))?;
    let expires_unix =
        (chrono::Utc::now() + chrono::Duration::days(SHARE_TOKEN_TTL_DAYS)).timestamp();
    let token = sign(&secret, &target_user_id, version, expires_unix);
    let url = format!("/share/manifest/{token}");
    Ok(Json(ShareTokenResponse { token, url }).into_response())
}

#[derive(Debug, Serialize)]
struct ManifestSection {
    entity_type: String,
    label: String,
    items: Vec<ManifestItem>,
}

#[derive(Debug, Serialize)]
struct ManifestItem {
    entity_id: String,
    entity_name: String,
    description: Option<String>,
}

#[derive(Debug, Serialize)]
struct ManifestResponse {
    user_id: UserId,
    sections: Vec<ManifestSection>,
}

pub(crate) async fn public_manifest_handler(
    Extension(host): Extension<HostContext>,
    State(pool): State<Arc<PgPool>>,
    Path(token): Path<String>,
) -> AdminResult<Response> {
    let secret = host
        .secrets()
        .manifest_signing_secret_seed()
        .map_err(AdminError::internal)?;
    let Some((user_id, version)) = verify(&secret, &token) else {
        return Err(AdminError::Unauthorized(
            "Invalid or revoked token".to_owned(),
        ));
    };

    // Why: this endpoint is unauthenticated, so a lookup failure of any kind —
    // missing row or database fault — answers the same way. Distinguishing them
    // would tell an anonymous caller which user ids exist.
    let current_version = match repositories::users::find_share_token_version(&pool, &user_id).await
    {
        Ok(Some(v)) => v,
        Ok(None) => {
            return Err(AdminError::Unauthorized(
                "Invalid or revoked token".to_owned(),
            ));
        },
        Err(e) => {
            tracing::warn!(error = %e, "Failed to load share_token_version for verification");
            return Err(AdminError::Unauthorized(
                "Invalid or revoked token".to_owned(),
            ));
        },
    };
    if current_version != version {
        return Err(AdminError::Unauthorized(
            "Token has been revoked".to_owned(),
        ));
    }

    Ok(Json(build_user_manifest(&host, &pool, &user_id).await?).into_response())
}

fn opt_desc(desc: String) -> Option<String> {
    if desc.is_empty() { None } else { Some(desc) }
}

fn collect_manifest_sections(
    services_path: &std::path::Path,
) -> Vec<repositories::users::access_control::SectionInput> {
    let mut sections_in: Vec<repositories::users::access_control::SectionInput> = Vec::new();

    if let Ok(servers) = repositories::mcp::mcp_servers::list_mcp_servers(services_path) {
        let rows = servers
            .into_iter()
            .map(|s| {
                let id = s.id.as_str().to_owned();
                (id.clone(), id, opt_desc(s.description))
            })
            .collect();
        sections_in.push(("mcp_server".into(), "MCP servers".into(), rows));
    }
    if let Ok(plugins) = repositories::marketplace::plugins::list_plugin_catalog(services_path) {
        let rows = plugins
            .into_iter()
            .map(|p| (p.id.as_str().to_owned(), p.name, opt_desc(p.description)))
            .collect();
        sections_in.push(("plugin".into(), "Plugins".into(), rows));
    }
    if let Ok(agents) = repositories::marketplace::plugins::list_agent_catalog(services_path) {
        let rows = agents
            .into_iter()
            .map(|a| (a.id.as_str().to_owned(), a.name, opt_desc(a.description)))
            .collect();
        sections_in.push(("agent".into(), "Agents".into(), rows));
    }
    if let Ok(skills) = repositories::marketplace::plugins::list_skill_catalog(services_path) {
        let rows = skills
            .into_iter()
            .map(|s| (s.id.as_str().to_owned(), s.name, opt_desc(s.description)))
            .collect();
        sections_in.push(("skill".into(), "Skills".into(), rows));
    }

    sections_in
}

async fn build_user_manifest(
    host: &HostContext,
    pool: &PgPool,
    user_id: &UserId,
) -> AdminResult<ManifestResponse> {
    let services_path = shared::get_services_path(host);
    let sections_in = collect_manifest_sections(&services_path);

    let matrix = repositories::users::access_control::filter_catalog_for_user(
        host,
        pool,
        user_id,
        sections_in,
    )
    .await?
    .ok_or_else(|| AdminError::NotFound("User not found".to_owned()))?;

    let sections = matrix
        .sections
        .into_iter()
        .map(|sec| ManifestSection {
            entity_type: sec.entity_type,
            label: sec.label,
            items: sec
                .rows
                .into_iter()
                .filter(|r| r.effective == "allow")
                .map(|r| ManifestItem {
                    entity_id: r.entity_id,
                    entity_name: r.entity_name,
                    description: r.description,
                })
                .collect(),
        })
        .collect();

    Ok(ManifestResponse {
        user_id: UserId::new(matrix.user.id),
        sections,
    })
}
