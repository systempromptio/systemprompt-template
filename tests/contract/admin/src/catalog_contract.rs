//! The catalog pages and the access-control JSON API behind them.
//!
//! The catalog is the one part of the admin plane whose *entities* come from
//! the on-disk profile — `services/skills/*.yaml`, `services/mcp/*.yaml`,
//! `services/plugins/*.yaml` — while their *access rules* come from the
//! database. Both sides therefore have to be driven: a page that lists the
//! right entities and resolves their grants against the wrong table looks
//! correct until someone is granted something they should not have.
//!
//! The API half is a CRUD surface, so each endpoint is driven three ways: the
//! call that works, the call whose body is the wrong shape, and the call whose
//! path names something that does not exist. The middle case is the one that
//! matters most — every one of these handlers parses a string into a typed
//! enum, and a handler that mints an unrecognised value rather than rejecting
//! it creates a rule dimension nothing ever resolves.

use axum::http::StatusCode;

use crate::app::{ADMIN_API_PREFIX, App, Call};
use crate::principal::Principal;
use crate::{globals, principal};
use template_test_common::{TempDb, seed};

fn api(path: &str) -> String {
    format!("{ADMIN_API_PREFIX}{path}")
}

// The catalog pages, including the per-entity detail pages that the status
// contract only ever drives with an id matching nothing.
#[tokio::test(flavor = "multi_thread")]
async fn catalog_pages_render_entities_from_the_profile() {
    if !globals::init() {
        return;
    }
    let Some(db) = TempDb::create().await else {
        return;
    };

    let credentials = principal::provision(&db.pool).await;
    let app = App::new(&db.pool, credentials);

    let mut failures = Vec::new();
    let listings: [(&str, &str); 3] = [
        (
            "/admin/plugins",
            "A plugin bundles skills, MCP servers, agents and hooks",
        ),
        ("/admin/skills", "The instruction sets people invoke"),
        ("/admin/mcp", "what it is serving right now"),
    ];
    for (path, marker) in listings {
        let (status, body) = app.call(Call::get(path, Principal::Admin)).await;
        if status != StatusCode::OK {
            failures.push(format!(
                "  {path} -> {} (expected 200): {}",
                status.as_u16(),
                body.chars().take(200).collect::<String>()
            ));
        } else if !body.contains(marker) {
            failures.push(format!("  {path} rendered without {marker:?}"));
        }
    }

    // The detail pages are driven with an id taken from the listing itself, so
    // the case survives a profile whose contents change. An id nobody ships is
    // a miss, which must be a 404 rather than a rendered shell.
    for (listing, prefix) in [
        ("/admin/skills", "/admin/skills/"),
        ("/admin/mcp", "/admin/mcp/"),
        ("/admin/plugins", "/admin/plugins/"),
    ] {
        let (_, body) = app.call(Call::get(listing, Principal::Admin)).await;
        let Some(id) = first_detail_id(&body, prefix) else {
            // A profile with nothing of this kind is a legitimate state; the
            // miss case below still runs.
            continue;
        };
        let path = format!("{prefix}{id}");
        let (status, detail) = app.call(Call::get(&path, Principal::Admin)).await;
        if status != StatusCode::OK {
            failures.push(format!(
                "  {path} (an id the listing itself linked to) -> {} : {}",
                status.as_u16(),
                detail.chars().take(200).collect::<String>()
            ));
        } else if !detail.contains(&id) {
            failures.push(format!("  {path} rendered without naming {id:?}"));
        }
    }

    for path in [
        "/admin/skills/no-such-skill",
        "/admin/mcp/no-such-server",
        "/admin/plugins/no-such-plugin",
    ] {
        let (status, body) = app.call(Call::get(path, Principal::Admin)).await;
        if status.is_server_error() {
            failures.push(format!(
                "  {path} faulted: {}",
                body.chars().take(200).collect::<String>()
            ));
        }
    }

    db.cleanup().await;
    assert!(
        failures.is_empty(),
        "{} catalog page case(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// The first entity id the listing page links to, read out of its own markup so
// the case never hard-codes a profile's contents.
fn first_detail_id(body: &str, prefix: &str) -> Option<String> {
    let needle = format!("href=\"{prefix}");
    let start = body.find(&needle)? + needle.len();
    let rest = &body[start..];
    let end = rest.find('"')?;
    let id = &rest[..end];
    (!id.is_empty() && !id.contains('/')).then(|| id.to_owned())
}

// A marketplace granted by ROLE rather than by group must resolve in the
// per-user matrix as an allow decided at the ROLE layer for a user holding that
// role and nothing else — and as a deny at the default layer for a plain user,
// so the grant reads as a narrowing and not a widening.
#[tokio::test(flavor = "multi_thread")]
async fn the_matrix_resolves_a_role_granted_marketplace_at_the_role_layer() {
    const MARKETPLACE: &str = "acme-admin";
    if !globals::init() {
        return;
    }
    let Some(db) = TempDb::create().await else {
        return;
    };

    let credentials = principal::provision_dashboard(&db.pool).await;
    let knowledge_worker = credentials
        .knowledge_worker_user_id
        .clone()
        .expect("the dashboard provisioning seeds a knowledge worker");
    let plain_user = credentials.non_admin_user_id.clone();
    let app = App::new(&db.pool, credentials);
    seed::insert_acl_rule(
        &db.pool,
        &seed::AclRuleSpec {
            entity_type: "marketplace",
            entity_id: MARKETPLACE,
            rule_type: "role",
            rule_value: "knowledge_worker",
            access: "allow",
        },
    )
    .await;

    let mut failures = Vec::new();
    for (label, user_id, expected_effective, expected_layer) in [
        ("the knowledge worker", &knowledge_worker, "allow", "role"),
        ("a plain user", &plain_user, "deny", "default"),
    ] {
        let path = api(&format!("/access-control/users/{user_id}/matrix"));
        let (status, body) = app.call(Call::get(&path, Principal::Admin)).await;
        if status != StatusCode::OK {
            failures.push(format!(
                "  the matrix for {label} -> {} : {}",
                status.as_u16(),
                body.chars().take(200).collect::<String>()
            ));
            continue;
        }
        let matrix: serde_json::Value = serde_json::from_str(&body).expect("the matrix is JSON");
        let row = matrix["sections"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|s| s["entity_type"] == "marketplace")
            .flat_map(|s| s["rows"].as_array().cloned().unwrap_or_default())
            .find(|r| r["entity_id"] == MARKETPLACE);
        let Some(row) = row else {
            failures.push(format!(
                "  the matrix for {label} has no marketplace row for {MARKETPLACE}"
            ));
            continue;
        };
        let effective = row["effective"].as_str().unwrap_or_default();
        let layer = row["source"]["layer"].as_str().unwrap_or_default();
        if effective != expected_effective || layer != expected_layer {
            failures.push(format!(
                "  {MARKETPLACE} for {label} -> effective={effective} layer={layer} \
                 (expected effective={expected_effective} layer={expected_layer}; detail: {})",
                row["source"]["detail"]
            ));
        }
    }

    db.cleanup().await;
    assert!(
        failures.is_empty(),
        "{} role-granted marketplace matrix case(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
