//! Inbound Slack apps: each app's `authz.allowed_roles` projected onto its
//! `slack_workspace:<workspace_id>` entity.
//!
//! The one entitlement `rules.yaml` does not declare. The gate stays with the
//! app it gates (`services/slack/*.yaml`), core writes the rows, and the
//! entity is closed to every role the app does not list. It runs at every
//! boot after the sync planes have been reconciled, and the access-control
//! plane leaves these entity kinds out of its drift
//! ([`crate::repositories::access_control::rules::EXTERNALLY_PROJECTED_KINDS`])
//! so an overwrite from `rules.yaml` never deletes a Slack gate.

use std::sync::Arc;

use sqlx::PgPool;
use systemprompt::models::authz::SubjectSourceHandle;
use systemprompt_governance::authz::{AccessControlIngestionService, IngestOptions};
use systemprompt_web_shared::HostContext;
use systemprompt_web_shared::error::MarketplaceError;

pub async fn load_slack_apps(host: &HostContext, pool: &PgPool) -> Result<usize, MarketplaceError> {
    let services = host.services();
    if services.slack_apps.is_empty() {
        return Ok(0);
    }

    // Why: core's ingestion takes the concrete subject handle while an
    // extension only holds the deployment's source behind a trait object, so
    // a fresh handle is bound to that source.
    let subjects = SubjectSourceHandle::default();
    subjects
        .bind(Arc::clone(host.subjects()))
        .map_err(|_already_bound| {
            MarketplaceError::Internal("subject source handle already bound".to_owned())
        })?;
    let svc = AccessControlIngestionService::from_pool(
        Arc::new(pool.clone()),
        host.services_view().clone(),
        subjects,
        Arc::clone(host.secrets()),
    );
    let ingested = svc
        .ingest_slack_apps(
            &services.slack_apps,
            IngestOptions {
                override_existing: true,
                delete_orphans: false,
                ..IngestOptions::default()
            },
        )
        .await
        .map_err(|e| MarketplaceError::Internal(e.to_string()))?;
    Ok(ingested.inserted + ingested.updated)
}
