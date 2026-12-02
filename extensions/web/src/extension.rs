//! The `WebExtension` composition member.
//!
//! Config loading lives in `systemprompt_web_site::config_loader` (public-site
//! sections) and `systemprompt_web_shared::config_loader` (console), beside the
//! types it deserialises; every read takes the services directory from the
//! member's [`crate::WebSettings`], so nothing is cached process-wide.

#[cfg(feature = "mcp")]
use std::sync::Arc;

#[cfg(any(feature = "content", feature = "mcp"))]
use systemprompt::database::DbPool;
#[cfg(feature = "mcp")]
use systemprompt::extension::Contributions;
#[cfg(feature = "mcp")]
use systemprompt::extension::mcp::{AccessRecorderSlot, SharedMcpAccessRecorder};
#[cfg(feature = "mcp")]
use systemprompt::extension::prelude::FactoryError;
#[cfg(feature = "content")]
use systemprompt::extension::prelude::MissingDependency;
#[cfg(any(feature = "content", feature = "mcp"))]
use systemprompt::extension::prelude::Resolved;
#[cfg(feature = "mcp")]
use systemprompt::users::UserRepository;
#[cfg(feature = "content")]
use systemprompt_web_content::EnrichmentRepository;

/// The template's web member: schemas, jobs, content providers, governance
/// providers and the web-root route set.
#[derive(Debug, Default, Clone, Copy)]
pub struct WebExtension;

impl WebExtension {
    pub const ID: &'static str = "web";

    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

#[cfg(feature = "content")]
pub(crate) fn enrichment_repository(
    r: &Resolved<'_>,
) -> Result<EnrichmentRepository, MissingDependency> {
    Ok(EnrichmentRepository::new(&r.get::<DbPool>()?))
}

#[cfg(feature = "mcp")]
pub(crate) fn contribute_mcp_access(c: &mut Contributions<'_>) {
    c.slot::<AccessRecorderSlot>().recorder(
        |r: &Resolved<'_>| -> Result<SharedMcpAccessRecorder, FactoryError> {
            let db = r.get::<DbPool>()?;
            Ok(Arc::new(crate::mcp_access::ActivityRecorder::new(
                UserRepository::new(&db),
                &db.write_pool(),
            )))
        },
    );
}
