//! Current subject and parent policies reused across one catalog request.

use crate::error::{AdminError, AdminResult};
use sqlx::PgPool;
use std::sync::Arc;
use systemprompt::identifiers::UserId;
use systemprompt::models::authz::SubjectAttributeSource;
use systemprompt_governance::authz::{
    AccessControlRepository, BulkKeepQuery, ChainSources, EntityKind, ParentChainIndex,
    SubjectAttributes, allowed_ids,
};
use systemprompt_web_shared::HostContext;

pub(crate) struct CatalogAccess {
    repo: AccessControlRepository,
    subjects: Arc<dyn SubjectAttributeSource>,
    user: UserId,
    roles: Vec<String>,
    attributes: SubjectAttributes,
    chains: ParentChainIndex,
}

impl CatalogAccess {
    pub(crate) async fn load(
        host: &HostContext,
        pool: &PgPool,
        user: &UserId,
    ) -> AdminResult<Self> {
        let identity = crate::repositories::users::queries::find_identity_envelope(pool, user)
            .await?
            .ok_or_else(|| AdminError::Unauthorized("Account unavailable".into()))?;
        if identity.status != "active" {
            return Err(AdminError::Forbidden("Active account required".into()));
        }
        let services = host.services();
        let repo = AccessControlRepository::from_pool(Arc::new(pool.clone()));
        let attributes = host.subjects().resolve_all(user).await?;
        let chains =
            ParentChainIndex::load(&repo, Arc::new(ChainSources::from_services(&services)))
                .await
                .map_err(AdminError::internal)?;
        Ok(Self {
            repo,
            subjects: Arc::clone(host.subjects()),
            user: user.clone(),
            roles: identity.roles,
            attributes,
            chains,
        })
    }

    pub(crate) async fn allowed(
        &self,
        kind: EntityKind,
        ids: &[String],
    ) -> AdminResult<std::collections::HashSet<String>> {
        allowed_ids(
            &self.repo,
            BulkKeepQuery {
                user_id: &self.user,
                roles: &self.roles,
                kind,
                ids,
                chains: &self.chains,
                attributes: &self.attributes,
                dimensions: self.subjects.dimensions(),
            },
        )
        .await
        .map_err(AdminError::internal)
    }
}
