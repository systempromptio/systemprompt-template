//! `publish_console_assets` job: bundles the console stylesheets, then copies
//! the web member's declared assets into `web/dist/`, where the static server
//! answers `/`, `/css` and `/js`.
//!
//! A composition that links the generator copies through core's
//! `copy_extension_assets` and the publish pipeline; this job is the same two
//! steps for a composition with no generator, so its console is served styled.

use std::sync::Arc;

use systemprompt::config::AppPaths;
use systemprompt::traits::{Job, JobContext, JobResult};

use super::{AssetDeclaration, AssetJobError, BundleAdminCssJob, CopyExtensionAssetsJob};

#[derive(Debug, Clone, Copy)]
pub struct PublishConsoleAssetsJob {
    assets: AssetDeclaration,
}

impl PublishConsoleAssetsJob {
    #[must_use]
    pub const fn new(assets: AssetDeclaration) -> Self {
        Self { assets }
    }

    pub async fn execute_publish(&self, paths: &AppPaths) -> Result<JobResult, AssetJobError> {
        BundleAdminCssJob::execute_bundle(paths).await?;
        CopyExtensionAssetsJob::execute_copy(paths, (self.assets)(paths)).await
    }
}

#[async_trait::async_trait]
impl Job for PublishConsoleAssetsJob {
    fn name(&self) -> &'static str {
        "publish_console_assets"
    }

    fn tags(&self) -> Vec<&'static str> {
        vec![crate::JOB_TAG]
    }

    fn description(&self) -> &'static str {
        "Bundles the console CSS and copies the console assets into web/dist"
    }

    fn schedule(&self) -> &'static str {
        "0 */15 * * * *"
    }

    async fn execute(
        &self,
        ctx: &JobContext,
    ) -> Result<JobResult, systemprompt::traits::ProviderError> {
        let paths = ctx.get::<Arc<AppPaths>>()?.as_ref();
        Ok(self.execute_publish(paths).await?)
    }
}
