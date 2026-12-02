//! Current database-backed group attributes for authorization.

use async_trait::async_trait;
use std::sync::Arc;
use systemprompt::governance::authz::{RuleType, SubjectAttributeProvider, SubjectDimension};
use systemprompt::identifiers::UserId;
use systemprompt::traits::authz::SubjectAttributeError;
use systemprompt_web_shared::GroupId;

use crate::authz::primary::lead_with_primary;
use crate::repositories::AdminRepositories;

const GROUP_SLUG: &str = "group";

// Why: below core's `ROLE` (200) so a group rule out-ranks the role band that
// grants a marketplace to every user, and above `project` (140) so a project
// rule stays the narrower of the two.
const GROUP_PRECEDENCE: u16 = 150;

#[must_use]
pub fn group_rule_type() -> RuleType {
    RuleType::extension(GROUP_SLUG)
        .unwrap_or_else(|e| unreachable!("`{GROUP_SLUG}` is a well-formed slug: {e}"))
}

#[must_use]
pub fn group_dimension() -> SubjectDimension {
    SubjectDimension {
        rule_type: group_rule_type(),
        label: "Group",
        precedence: GROUP_PRECEDENCE,
    }
}

#[expect(
    clippy::unused_async,
    reason = "Retains the public invalidation API after removing membership caches"
)]
pub async fn invalidate(_user_id: &UserId) {}

#[derive(Debug)]
pub struct GroupAttributeProvider {
    repos: Arc<AdminRepositories>,
}

impl GroupAttributeProvider {
    #[must_use]
    pub const fn new(repos: Arc<AdminRepositories>) -> Self {
        Self { repos }
    }
}

#[async_trait]
impl SubjectAttributeProvider for GroupAttributeProvider {
    fn dimension(&self) -> SubjectDimension {
        group_dimension()
    }

    // Why: the primary group leads so the quota bucket and the cost
    // attribution key are the same group — see `authz::primary`.
    async fn values_for(&self, user_id: &UserId) -> Result<Vec<String>, SubjectAttributeError> {
        let ids: Vec<String> = self
            .repos
            .groups
            .list_group_ids_for_user(user_id)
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
            .and_then(|d| d.primary_group_id);
        Ok(lead_with_primary(
            primary.as_ref().map(GroupId::as_str),
            ids,
        ))
    }
}
