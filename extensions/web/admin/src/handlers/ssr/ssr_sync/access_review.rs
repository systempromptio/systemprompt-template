//! The Access review tab of `/admin/sync`: the access-control drift as one
//! row per entity, each settled on its own — apply code, keep the database,
//! or export — with the whole-plane card below for the rare wholesale move.

use crate::env::AdminEnv;

use serde::Serialize;

use crate::error::{AdminError, AdminResult};
use crate::handlers::ssr::entity_urls::entity_access_url;
use crate::handlers::ssr::sync_plane::{PlaneCardView, plane_card_by_id};
use crate::repositories::AdminRepositories;
use crate::repositories::sync::access_control::{PLANE_ID, declared_now};
use crate::repositories::sync::attention::{ReviewSplit, ReviewedEntity};

#[derive(Debug, Serialize)]
pub(crate) struct ReviewRowView {
    #[serde(flatten)]
    pub entity: ReviewedEntity,
    pub entity_url: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct AccessReviewView {
    pub pending: Vec<ReviewRowView>,
    pub kept: Vec<ReviewRowView>,
    pub pending_count: usize,
    pub kept_count: usize,
    pub not_live_count: usize,
    pub unreadable: Option<String>,
    pub export_url: String,
    pub plane: Option<PlaneCardView>,
}

fn rows(list: Vec<ReviewedEntity>) -> Vec<ReviewRowView> {
    list.into_iter()
        .map(|entity| ReviewRowView {
            entity_url: entity_access_url(&entity.review.entity_type, &entity.review.entity_id),
            entity,
        })
        .collect()
}

async fn split(env: &AdminEnv, repos: &AdminRepositories) -> AdminResult<ReviewSplit> {
    let declared = declared_now(env).await?;
    let drift = repos.sync.acl_drift_now(&declared).await?;
    repos
        .sync
        .reviews_for(&drift)
        .await
        .map_err(AdminError::from)
}

pub(super) async fn access_review(
    env: &AdminEnv,
    repos: &AdminRepositories,
) -> AdminResult<AccessReviewView> {
    let mut view = AccessReviewView {
        export_url: format!("/api/public/admin/sync/planes/{PLANE_ID}/export"),
        plane: plane_card_by_id(env, repos, PLANE_ID, "").await?,
        ..AccessReviewView::default()
    };
    match split(env, repos).await {
        Ok(split) => {
            view.not_live_count = split.pending.iter().filter(|r| r.review.not_live).count();
            view.pending_count = split.pending.len();
            view.pending = rows(split.pending);
            view.kept_count = split.kept.len();
            view.kept = rows(split.kept);
        },
        Err(error) => {
            tracing::warn!(?error, "access drift unreadable for the access review");
            view.unreadable = Some(error.to_string());
        },
    }
    Ok(view)
}
