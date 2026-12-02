//! Current database-backed project attributes for authorization.

use async_trait::async_trait;
use std::sync::Arc;
use systemprompt::governance::authz::{RuleType, SubjectAttributeProvider, SubjectDimension};
use systemprompt::identifiers::UserId;
use systemprompt::traits::authz::SubjectAttributeError;
use systemprompt_web_shared::ProjectId;

use crate::authz::primary::lead_with_primary;
use crate::repositories::AdminRepositories;

const PROJECT_SLUG: &str = "project";

// Why: the narrowest of the tenant dimensions — a project rule is the most
// specific statement an operator can make about who a user is, so it out-ranks
// their group (150) and every band above it.
const PROJECT_PRECEDENCE: u16 = 140;

#[must_use]
pub fn project_rule_type() -> RuleType {
    RuleType::extension(PROJECT_SLUG)
        .unwrap_or_else(|e| unreachable!("`{PROJECT_SLUG}` is a well-formed slug: {e}"))
}

#[must_use]
pub fn project_dimension() -> SubjectDimension {
    SubjectDimension {
        rule_type: project_rule_type(),
        label: "Project",
        precedence: PROJECT_PRECEDENCE,
    }
}

#[expect(
    clippy::unused_async,
    reason = "Retains the public invalidation API after removing membership caches"
)]
pub async fn invalidate(_user_id: &UserId) {}

#[derive(Debug)]
pub struct ProjectAttributeProvider {
    repos: Arc<AdminRepositories>,
}

impl ProjectAttributeProvider {
    #[must_use]
    pub const fn new(repos: Arc<AdminRepositories>) -> Self {
        Self { repos }
    }
}

#[async_trait]
impl SubjectAttributeProvider for ProjectAttributeProvider {
    fn dimension(&self) -> SubjectDimension {
        project_dimension()
    }

    // Why: the primary project leads so the quota bucket and the cost
    // attribution key are the same project — see `authz::primary`.
    async fn values_for(&self, user_id: &UserId) -> Result<Vec<String>, SubjectAttributeError> {
        let ids: Vec<String> = self
            .repos
            .projects
            .list_project_ids_for_user(user_id)
            .await
            .map_err(|e| SubjectAttributeError::Lookup(Box::new(e)))?
            .into_iter()
            .map(|id| id.as_str().to_owned())
            .collect();
        let primary = self
            .repos
            .scope
            .find_scope_defaults(user_id)
            .await
            .map_err(|e| SubjectAttributeError::Lookup(Box::new(e)))?
            .and_then(|d| d.primary_project_id);
        Ok(lead_with_primary(
            primary.as_ref().map(ProjectId::as_str),
            ids,
        ))
    }
}
