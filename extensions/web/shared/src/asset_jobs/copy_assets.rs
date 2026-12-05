//! The publish pipeline's asset copy: copies the web member's declared assets
//! into `web/dist/` out of turn. The scheduled `copy_extension_assets` job is
//! core's generator member, which copies the same declaration from the
//! admitted assets the web member hands core.
//!
//! Runs after the CSS and JS bundle jobs, whose output it picks up.

use std::path::Path;

use systemprompt::config::AppPaths;
use systemprompt::extension::{AssetDefinition, AssetPaths};
use systemprompt::traits::JobResult;

use super::AssetJobError;

const MEMBER_ID: &str = "web";

pub type AssetDeclaration = fn(&dyn AssetPaths) -> Vec<AssetDefinition>;

#[derive(Debug, Clone, Copy)]
pub struct CopyExtensionAssetsJob;

impl CopyExtensionAssetsJob {
    pub async fn execute_copy(
        paths: &AppPaths,
        declared: Vec<AssetDefinition>,
    ) -> Result<JobResult, AssetJobError> {
        let start_time = std::time::Instant::now();

        tracing::info!("Copy extension assets job started");

        let assets: Vec<(&str, AssetDefinition)> = declared
            .into_iter()
            .map(|asset| (MEMBER_ID, asset))
            .collect();

        if assets.is_empty() {
            let duration_ms = u64::try_from(start_time.elapsed().as_millis()).unwrap_or(u64::MAX);
            tracing::info!(duration_ms, "No extension assets to copy");
            return Ok(JobResult::success()
                .with_stats(0, 0)
                .with_duration(duration_ms));
        }

        let (copied, failed) = copy_all_assets(paths.web().dist(), assets).await?;

        let duration_ms = u64::try_from(start_time.elapsed().as_millis()).unwrap_or(u64::MAX);

        tracing::info!(
            copied,
            failed,
            duration_ms,
            "Copy extension assets job completed"
        );

        Ok(JobResult::success()
            .with_stats(copied, failed)
            .with_duration(duration_ms))
    }
}

pub async fn copy_all_assets(
    dist_dir: &Path,
    assets: Vec<(&str, AssetDefinition)>,
) -> Result<(u64, u64), AssetJobError> {
    let mut copied = 0u64;
    let mut failed = 0u64;

    for (ext_id, asset) in assets {
        match copy_asset(dist_dir, ext_id, &asset).await {
            Ok(()) => copied += 1,
            Err(e) => {
                if asset.is_required() {
                    return Err(e);
                }
                tracing::warn!(
                    extension = %ext_id,
                    asset = %asset.source().display(),
                    error = %e,
                    "Optional asset copy failed"
                );
                failed += 1;
            },
        }
    }

    Ok((copied, failed))
}

pub async fn copy_asset(
    dist_dir: &Path,
    ext_id: &str,
    asset: &AssetDefinition,
) -> Result<(), AssetJobError> {
    let dest_path = dist_dir.join(asset.destination());

    if let Some(parent) = dest_path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    tokio::fs::copy(asset.source(), &dest_path).await?;

    tracing::debug!(
        extension = %ext_id,
        source = %asset.source().display(),
        destination = %dest_path.display(),
        "Copied extension asset"
    );

    Ok(())
}
