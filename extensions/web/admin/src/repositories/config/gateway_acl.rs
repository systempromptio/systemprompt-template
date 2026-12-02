//! Thin gateway-route convenience wrappers around the unified
//! `systemprompt::governance::authz` core crate.
//!
//! Types and the resolver are re-exported directly from
//! `systemprompt::governance::authz` so handler call sites compile unchanged.
//! The repository functions below preserve the historical `(pool, route_id,
//! ...)` signatures while delegating
//! to [`systemprompt::governance::authz::AccessControlRepository`] with
//! `entity_type = "gateway_route"`. Use the core repository directly for any
//! new entity types (`mcp_server`, etc.).
//!
//! Note: `default_included` lives on `access_control_entities` post-migration
//! 007, fetched via `get_entity` / `upsert_entity`.

use std::collections::HashMap;
use std::sync::Arc;
use systemprompt::identifiers::RouteId;

use systemprompt::governance::authz::{
    AccessControlRepository, AuthzError, EntityKind, EntityRow, UpsertRuleParams,
};

use crate::repositories::ConfigRepository;
pub use systemprompt::governance::authz::resolver::resolve;
pub use systemprompt::governance::authz::{Access, AccessRule, Decision, RuleType};

const ENTITY_TYPE: EntityKind = EntityKind::GatewayRoute;

impl ConfigRepository {
    fn repo(&self) -> AccessControlRepository {
        AccessControlRepository::from_pool(Arc::new(self.pool.clone()))
    }

    pub async fn list_rules_for_route(
        &self,
        route_id: &RouteId,
    ) -> Result<Vec<AccessRule>, sqlx::Error> {
        self.repo()
            .list_rules_for_entity(ENTITY_TYPE, route_id.as_str())
            .await
            .map_err(|e| map_err(&e))
    }

    pub async fn list_rules_bulk(
        &self,
        route_ids: &[String],
    ) -> Result<HashMap<String, Vec<AccessRule>>, sqlx::Error> {
        self.repo()
            .list_rules_bulk(ENTITY_TYPE, route_ids)
            .await
            .map_err(|e| map_err(&e))
    }

    pub async fn upsert_rule(
        &self,
        route_id: &RouteId,
        rule_type: RuleType,
        rule_value: &str,
        access: Access,
    ) -> Result<AccessRule, sqlx::Error> {
        self.repo()
            .upsert_rule(UpsertRuleParams {
                entity_type: ENTITY_TYPE,
                entity_id: route_id.as_str(),
                rule_type,
                rule_value,
                access,
                justification: None,
                source: crate::authz::CONSOLE_SOURCE,
            })
            .await
            .map_err(|e| map_err(&e))
    }

    pub async fn delete_rule(&self, rule_id: &str) -> Result<bool, sqlx::Error> {
        let id = systemprompt::identifiers::RuleId::new(rule_id.to_owned());
        self.repo().delete_rule(&id).await.map_err(|e| map_err(&e))
    }

    pub async fn find_entity(&self, route_id: &RouteId) -> Result<Option<EntityRow>, sqlx::Error> {
        self.repo()
            .get_entity(ENTITY_TYPE, route_id.as_str())
            .await
            .map_err(|e| map_err(&e))
    }
}

fn map_err(err: &AuthzError) -> sqlx::Error {
    sqlx::Error::Decode(err.to_string().into())
}
