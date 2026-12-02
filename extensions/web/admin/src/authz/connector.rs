//! Current database-backed connector attributes for authorization.
//!
//! The dimension's values are the MCP server ids whose connection is ready
//! for the user — the same [`Connection::readiness`] the bridge manifest
//! gates on — so a rule written at `rule_value = <server id>` opens an entity
//! only to the people whose calls to that server will actually work, and the
//! manifest never carries a server the rule would refuse.
//!
//! [`Connection::readiness`]: crate::services::connector_accounts::Connection::readiness

use async_trait::async_trait;
use std::sync::Arc;
use systemprompt::governance::authz::{RuleType, SubjectAttributeProvider, SubjectDimension};
use systemprompt::identifiers::UserId;
use systemprompt::manifest::services::InstallServicesView;
use systemprompt::traits::authz::SubjectAttributeError;

use crate::repositories::AdminRepositories;
use crate::services::connector_accounts::Connection;

const CONNECTOR_SLUG: &str = "connector";

// Why: above `group` (150) and below core's `role` (200). A connection rule
// is narrower than group membership — it names the people holding a grant,
// not a team — so it out-ranks the group band and still yields to a person
// rule.
const CONNECTOR_PRECEDENCE: u16 = 160;

#[must_use]
pub fn connector_rule_type() -> RuleType {
    RuleType::extension(CONNECTOR_SLUG)
        .unwrap_or_else(|e| unreachable!("`{CONNECTOR_SLUG}` is a well-formed slug: {e}"))
}

#[must_use]
pub fn connector_dimension() -> SubjectDimension {
    SubjectDimension {
        rule_type: connector_rule_type(),
        label: "Connected server",
        precedence: CONNECTOR_PRECEDENCE,
    }
}

#[derive(Debug)]
pub struct ConnectorAttributeProvider {
    repos: Arc<AdminRepositories>,
    services: InstallServicesView,
}

impl ConnectorAttributeProvider {
    #[must_use]
    pub const fn new(repos: Arc<AdminRepositories>, services: InstallServicesView) -> Self {
        Self { repos, services }
    }
}

#[async_trait]
impl SubjectAttributeProvider for ConnectorAttributeProvider {
    fn dimension(&self) -> SubjectDimension {
        connector_dimension()
    }

    async fn values_for(&self, user_id: &UserId) -> Result<Vec<String>, SubjectAttributeError> {
        let snapshot = crate::services::connector_accounts::get_connections(
            &self.repos,
            &self.services.config(),
            user_id,
        )
        .await
        .map_err(|e| SubjectAttributeError::Lookup(Box::new(e)))?;
        Ok(snapshot
            .connections
            .into_iter()
            .filter(Connection::is_ready)
            .map(|c| c.provider)
            .collect())
    }
}
