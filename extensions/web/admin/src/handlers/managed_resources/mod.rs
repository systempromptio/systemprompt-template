//! Owner-authenticated source and revision authoring; no implicit activation.

use crate::error::{AdminError, AdminResult};
use crate::handlers::shared::require_write_origin;
use crate::routes::managed_state::ManagedState;
use crate::types::UserContext;
use axum::extract::Path;
use axum::http::{HeaderMap, StatusCode};
use std::sync::Arc;

use axum::{Extension, Json};
use serde::Deserialize;
use systemprompt::config::AppPaths;
use systemprompt::identifiers::{
    ManagedReconciliationId, ManagedResourceId, ManagedSourceId, ResourceRevisionId,
    SourceSnapshotId, WithdrawalProposalId,
};
use systemprompt::marketplace::managed::{
    ConflictDecision, GitSyncRequest, NewResource, NewRevision, ReconciliationRequest,
    RevisionFiles, RevisionManifest, SnapshotProvenance, SourceSpec,
};
use systemprompt_web_shared::HostContext;

mod publication;
pub(crate) use publication::*;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CreateSource {
    name: String,
    specification: SourceSpec,
}

pub(crate) async fn create_source(
    Extension(host): Extension<HostContext>,
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    headers: HeaderMap,
    Json(input): Json<CreateSource>,
) -> AdminResult<(StatusCode, Json<ManagedSourceId>)> {
    require_write_origin(&host, &headers)?;
    let id = state
        .repository
        .register_source(&state.owner, &input.name, &input.specification)
        .await?;
    Ok((StatusCode::CREATED, Json(id)))
}

pub(crate) async fn source(
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    Path(id): Path<ManagedSourceId>,
) -> AdminResult<Json<SourceSpec>> {
    Ok(Json(state.repository.get_source(&state.owner, &id).await?))
}

pub(crate) async fn capture_snapshot(
    Extension(host): Extension<HostContext>,
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    Path(id): Path<ManagedSourceId>,
    headers: HeaderMap,
    Json(input): Json<SnapshotProvenance>,
) -> AdminResult<(StatusCode, Json<SourceSnapshotId>)> {
    require_write_origin(&host, &headers)?;
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .repository
                .capture_snapshot(&state.owner, &id, &input)
                .await?,
        ),
    ))
}

pub(crate) async fn sync_git(
    Extension(host): Extension<HostContext>,
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    Path(id): Path<ManagedSourceId>,
    headers: HeaderMap,
    Json(input): Json<GitSyncRequest>,
) -> AdminResult<Json<systemprompt::marketplace::managed::GitSyncResult>> {
    require_write_origin(&host, &headers)?;
    if input.source_id != id {
        return Err(AdminError::Conflict(
            "Source path and body differ".to_owned(),
        ));
    }
    Ok(Json(
        systemprompt::system::managed::git_sources::GitSourceOrchestrator::new(
            state.repository.clone(),
            scratch_root(&host)?,
            Arc::clone(host.secrets()),
        )
        .synchronize(&state.owner, &input)
        .await?,
    ))
}

fn scratch_root(host: &HostContext) -> AdminResult<std::path::PathBuf> {
    let profile = host.profile();
    let paths = AppPaths::from_profile(
        &profile.paths,
        profile.path_resolution(),
        Some(host.services_dir()),
    )
    .map_err(AdminError::internal)?;
    Ok(paths.storage().scratch().to_path_buf())
}

pub(crate) async fn begin_reconciliation(
    Extension(host): Extension<HostContext>,
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    headers: HeaderMap,
    Json(input): Json<ReconciliationRequest>,
) -> AdminResult<(
    StatusCode,
    Json<systemprompt::marketplace::managed::ReconciliationRecord>,
)> {
    require_write_origin(&host, &headers)?;
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .repository
                .begin_reconciliation(&state.owner, &input)
                .await?,
        ),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ResolveConflict {
    path: String,
    resolution: systemprompt::marketplace::managed::ConflictResolution,
    resolved_digest: Option<String>,
}

pub(crate) async fn resolve_conflict(
    Extension(host): Extension<HostContext>,
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    Path(id): Path<ManagedReconciliationId>,
    headers: HeaderMap,
    Json(input): Json<ResolveConflict>,
) -> AdminResult<StatusCode> {
    require_write_origin(&host, &headers)?;
    state
        .repository
        .resolve_reconciliation_conflict(
            &state.owner,
            &id,
            &ConflictDecision {
                path: &input.path,
                resolution: input.resolution,
                resolved_digest: input.resolved_digest.as_deref(),
            },
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CompleteReconciliation {
    revision_id: ResourceRevisionId,
}

pub(crate) async fn complete_reconciliation(
    Extension(host): Extension<HostContext>,
    Extension(user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    Path(id): Path<ManagedReconciliationId>,
    headers: HeaderMap,
    Json(input): Json<CompleteReconciliation>,
) -> AdminResult<StatusCode> {
    require_write_origin(&host, &headers)?;
    state
        .repository
        .complete_reconciliation(&state.owner, &user.user_id, &id, &input.revision_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn withdrawal_proposals(
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
) -> AdminResult<Json<Vec<systemprompt::marketplace::managed::WithdrawalProposal>>> {
    Ok(Json(
        state
            .repository
            .list_withdrawal_proposals(&state.owner)
            .await?,
    ))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DecideWithdrawal {
    approved: bool,
}

pub(crate) async fn decide_withdrawal(
    Extension(host): Extension<HostContext>,
    Extension(user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    Path(id): Path<WithdrawalProposalId>,
    headers: HeaderMap,
    Json(input): Json<DecideWithdrawal>,
) -> AdminResult<StatusCode> {
    require_write_origin(&host, &headers)?;
    state
        .repository
        .decide_withdrawal_proposal(&state.owner, &user.user_id, &id, input.approved)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn bind_resource(
    Extension(host): Extension<HostContext>,
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    headers: HeaderMap,
    Json(input): Json<NewResource>,
) -> AdminResult<(StatusCode, Json<ManagedResourceId>)> {
    require_write_origin(&host, &headers)?;
    Ok((
        StatusCode::CREATED,
        Json(state.repository.bind_resource(&state.owner, &input).await?),
    ))
}

pub(crate) async fn create_revision(
    Extension(host): Extension<HostContext>,
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    headers: HeaderMap,
    Json(input): Json<NewRevision>,
) -> AdminResult<(StatusCode, Json<ResourceRevisionId>)> {
    require_write_origin(&host, &headers)?;
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .repository
                .create_revision(&state.owner, &input)
                .await?,
        ),
    ))
}

pub(crate) async fn revision(
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    Path(id): Path<ResourceRevisionId>,
) -> AdminResult<Json<RevisionManifest>> {
    Ok(Json(
        state.repository.get_revision(&state.owner, &id).await?,
    ))
}

pub(crate) async fn files(
    Extension(_user): Extension<UserContext>,
    Extension(state): Extension<Arc<ManagedState>>,
    Path(id): Path<ResourceRevisionId>,
) -> AdminResult<([(&'static str, &'static str); 2], Json<RevisionFiles>)> {
    Ok((
        [
            ("cache-control", "no-store"),
            ("x-content-type-options", "nosniff"),
        ],
        Json(
            state
                .repository
                .get_revision_files(&state.owner, &id)
                .await?,
        ),
    ))
}
