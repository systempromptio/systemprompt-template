//! Publication lifecycle evidence.
//!
//! Every reviewed generation of every managed resource, with the delivery
//! state and receipt count that generation earned and the content hash the
//! reviewer recorded against it.
//!
//! `comparison_evidence` is the reviewer's verbatim JSON and its `recorded`
//! map is serde-flattened, so the provenance hashes sit at the top level of
//! the document rather than under a `recorded` key.

use serde::Serialize;
use sqlx::types::Json;
use systemprompt::identifiers::{ManagedResourceId, UserId};
use systemprompt::marketplace::inventory::InstallationCoverage;

use crate::repositories::{AnalysisRepository, RepoError};

#[derive(Debug, Clone)]
pub struct PublicationLifecycleRow {
    pub resource_id: String,
    pub resource_key: String,
    pub publication_id: String,
    pub review_id: String,
    pub generation: i64,
    pub action: String,
    pub revision_id: Option<String>,
    pub bundle_digest: Option<String>,
    pub reviewer_id: String,
    pub limitations: String,
    pub distribution_status: String,
    pub installation_receipts: i64,
    pub provenance_hash: Option<String>,
}

impl AnalysisRepository {
    pub async fn list_publication_lifecycle(
        &self,
        owner: &str,
    ) -> Result<Vec<PublicationLifecycleRow>, RepoError> {
        Ok(self
            .core
            .managed
            .list_publication_lifecycle(&UserId::new(owner))
            .await?
            .into_iter()
            .map(|row| PublicationLifecycleRow {
                resource_id: row.resource_id.to_string(),
                resource_key: row.resource_key,
                publication_id: row.publication_id.to_string(),
                review_id: row.review_id.to_string(),
                generation: row.generation,
                action: row.action,
                revision_id: row.revision_id.map(|r| r.to_string()),
                bundle_digest: row.bundle_digest,
                reviewer_id: row.reviewer_id.to_string(),
                limitations: row.limitations,
                distribution_status: row.distribution_status,
                installation_receipts: row.installation_receipts,
                provenance_hash: row.provenance_hash,
            })
            .collect())
    }

    pub async fn list_resource_coverage(
        &self,
        owner: &str,
    ) -> Result<Vec<ResourceCoverageRow>, RepoError> {
        Ok(self
            .core
            .managed
            .list_installation_coverage(&UserId::new(owner))
            .await?
            .into_iter()
            .map(|c| ResourceCoverageRow {
                resource_id: c.resource_id,
                resource_key: c.resource_key,
                body: Json(c.coverage),
            })
            .collect())
    }
}

/// Device coverage for one managed resource: how many entitled devices
/// acknowledged the currently published generation.
#[derive(Debug, Clone, Serialize)]
pub struct ResourceCoverageRow {
    pub resource_id: ManagedResourceId,
    pub resource_key: String,
    pub body: Json<InstallationCoverage>,
}
