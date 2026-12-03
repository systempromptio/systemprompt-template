//! `sitemap_generation` job: writes `sitemap.xml` from published content.

use std::sync::Arc;

use systemprompt::config::AppPaths;
use systemprompt::database::DbPool;
use systemprompt::generator::generate_sitemap;
use systemprompt::traits::{Job, JobContext, JobResult};

use crate::error::JobError;

#[derive(Debug, Clone, Copy, Default)]
pub struct SitemapGenerationJob;

#[async_trait::async_trait]
impl Job for SitemapGenerationJob {
    fn name(&self) -> &'static str {
        "sitemap_generation"
    }

    fn tags(&self) -> Vec<&'static str> {
        vec![crate::registry::JOB_TAG]
    }

    fn description(&self) -> &'static str {
        "Generates sitemap.xml from all published content"
    }

    fn schedule(&self) -> &'static str {
        "0 0 * * * *"
    }
    async fn execute(
        &self,
        ctx: &JobContext,
    ) -> Result<JobResult, systemprompt::traits::ProviderError> {
        Ok(execute_inner(ctx).await?)
    }
}

async fn execute_inner(ctx: &JobContext) -> Result<JobResult, JobError> {
    let start = std::time::Instant::now();

    tracing::info!("Sitemap generation started");

    let db_pool = ctx.get::<DbPool>()?;
    let paths = ctx.get::<Arc<AppPaths>>()?.as_ref();

    let content_repo = systemprompt::content::ContentRepository::new(db_pool);

    let config = ctx.get::<Arc<systemprompt::manifest::Config>>()?;
    generate_sitemap(content_repo, config, paths).await?;

    let duration_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);

    tracing::info!(duration_ms, "Sitemap generation completed");

    Ok(JobResult::success().with_duration(duration_ms))
}

systemprompt::traits::submit_job!(&SitemapGenerationJob);
