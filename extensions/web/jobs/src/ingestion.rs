//! `blog_content_ingestion` job: ingests the blog config's markdown sources
//! through core's content ingestion, with the composition's frontmatter
//! processors, and on request prunes the rows whose file is gone.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use serde::Deserialize;
use systemprompt::config::AppPaths;
use systemprompt::content::{
    ContentHooks, ContentRepository, IngestionOptions, IngestionService, IngestionSource,
};
use systemprompt::database::DbPool;
use systemprompt::identifiers::SourceId;
use systemprompt::traits::{Job, JobContext, JobResult, ProviderError};
use systemprompt_web_shared::config::BlogConfigValidated;
use walkdir::WalkDir;

use crate::error::JobError;

#[derive(Debug, Clone, Copy, Default)]
pub struct ContentIngestionJob;

#[async_trait::async_trait]
impl Job for ContentIngestionJob {
    fn name(&self) -> &'static str {
        "blog_content_ingestion"
    }

    fn tags(&self) -> Vec<&'static str> {
        vec![systemprompt_web_shared::JOB_TAG]
    }

    fn description(&self) -> &'static str {
        "Ingests markdown content from configured blog directories into the database. Set the `delete_orphans` job parameter to true to clean up orphaned records."
    }

    fn schedule(&self) -> &'static str {
        "0 0 * * * *"
    }

    async fn execute(&self, ctx: &JobContext) -> Result<JobResult, ProviderError> {
        Ok(execute_inner(ctx).await?)
    }
}

async fn execute_inner(ctx: &JobContext) -> Result<JobResult, JobError> {
    let start = std::time::Instant::now();
    let db = ctx.get::<DbPool>()?;
    let paths = ctx.get::<Arc<AppPaths>>()?;
    let Some(config) = BlogConfigValidated::load_for_services(paths.system().services())? else {
        tracing::debug!(
            "Blog content ingestion skipped: no blog config configured for this profile"
        );
        return Ok(JobResult::success().with_message("skipped: no blog config"));
    };
    let hooks = ctx.get::<Arc<ContentHooks>>()?;
    let repository = ContentRepository::new(db);
    let service = IngestionService::new(
        db,
        repository.clone(),
        hooks.frontmatter_processors().to_vec(),
    );
    let prune = ctx
        .get_parameter("delete_orphans")
        .is_some_and(|v| v.eq_ignore_ascii_case("true") || v == "1");

    let (mut processed, mut failed, mut pruned) = (0u64, 0u64, 0u64);
    for source in config.enabled_sources() {
        let ingest = IngestionSource::new(
            source.source_id(),
            source.source_id().as_str(),
            source.category_id(),
        );
        let options = IngestionOptions::default()
            .with_override(source.override_existing())
            .with_recursive(true);
        let report = service
            .ingest_directory(source.path(), &ingest, options)
            .await?;
        for error in &report.errors {
            tracing::warn!(source_id = %source.source_id(), error = %error, "Ingestion warning");
        }
        processed += report.files_processed as u64;
        failed += report.errors.len() as u64;
        if prune {
            pruned += prune_orphans(&repository, source.source_id(), source.path()).await?;
        }
    }

    let duration_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
    tracing::info!(
        files_processed = processed,
        orphans_deleted = pruned,
        errors = failed,
        duration_ms,
        "Blog content ingestion completed"
    );
    Ok(JobResult::success()
        .with_stats(processed, failed)
        .with_duration(duration_ms))
}

async fn prune_orphans(
    repository: &ContentRepository,
    source_id: &SourceId,
    dir: &Path,
) -> Result<u64, JobError> {
    let on_disk = slugs_on_disk(dir)?;
    if on_disk.is_empty() {
        return Ok(0);
    }
    let mut pruned = 0;
    for (slug, locale) in repository
        .list_slugs_with_locales_by_source(source_id)
        .await?
    {
        if on_disk.contains(&slug) {
            continue;
        }
        if let Some(content) = repository
            .find_by_source_and_slug(source_id, &slug, &locale)
            .await?
        {
            repository.delete(&content.id).await?;
            pruned += 1;
        }
    }
    if pruned > 0 {
        tracing::info!(source_id = %source_id, deleted = pruned, "Deleted orphaned content records");
    }
    Ok(pruned)
}

#[derive(Deserialize)]
struct Frontmatter {
    slug: String,
}

fn slugs_on_disk(dir: &Path) -> Result<HashSet<String>, JobError> {
    let mut slugs = HashSet::new();
    for entry in WalkDir::new(dir).follow_links(true) {
        let entry = entry.map_err(std::io::Error::from)?;
        if entry.path().extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let text = std::fs::read_to_string(entry.path())?;
        let Some(rest) = text.strip_prefix("---") else {
            continue;
        };
        let Some(end) = rest.find("---") else {
            continue;
        };
        slugs.insert(serde_yaml::from_str::<Frontmatter>(&rest[..end])?.slug);
    }
    Ok(slugs)
}
