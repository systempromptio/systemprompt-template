//! Grants on `access_control_rules`, read and replaced through core's
//! `AccessControlRepository`: one transaction per replace, and a grant the
//! console left alone keeps its source and justification.

use std::collections::HashMap;
use std::str::FromStr;

use systemprompt::governance::authz::{Access, AuthzError, EntityKind, RuleGrant, RuleRecord};

use crate::repositories::{RepoError, UsersRepository};
use crate::types::access_control::{AccessControlRule, AccessControlRuleInput, AccessDecision};

impl From<RuleRecord> for AccessControlRule {
    fn from(r: RuleRecord) -> Self {
        Self {
            id: r.rule.id.to_string(),
            entity_type: r.kind.as_str().to_owned(),
            entity_id: r.entity_id,
            rule_type: r.rule.rule_type,
            rule_value: r.rule.rule_value,
            access: match r.rule.access {
                Access::Allow => AccessDecision::Allow,
                Access::Deny => AccessDecision::Deny,
            },
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

impl UsersRepository {
    async fn rule_records(
        &self,
        kind: Option<EntityKind>,
        entity_id: Option<&str>,
    ) -> Result<Vec<AccessControlRule>, AuthzError> {
        Ok(self
            .core
            .access
            .list_rule_records(kind, entity_id)
            .await?
            .into_iter()
            .map(AccessControlRule::from)
            .collect())
    }

    pub async fn list_all_rules(&self) -> Result<Vec<AccessControlRule>, RepoError> {
        Ok(self.rule_records(None, None).await?)
    }

    pub async fn count_assignments_by_entity_type(
        &self,
        entity_type: &str,
    ) -> Result<HashMap<String, i64>, RepoError> {
        let Ok(kind) = EntityKind::from_str(entity_type) else {
            return Ok(HashMap::new());
        };
        let mut counts = HashMap::new();
        for rule in self.rule_records(Some(kind), None).await? {
            *counts.entry(rule.entity_id).or_insert(0) += 1;
        }
        Ok(counts)
    }

    pub async fn list_rules_for_entity(
        &self,
        entity_type: &str,
        entity_id: &str,
    ) -> Result<Vec<AccessControlRule>, RepoError> {
        let Ok(kind) = EntityKind::from_str(entity_type) else {
            return Ok(Vec::new());
        };
        Ok(self.rule_records(Some(kind), Some(entity_id)).await?)
    }

    pub async fn set_entity_rules(
        &self,
        entity_type: EntityKind,
        entity_id: &str,
        rules: &[AccessControlRuleInput],
    ) -> Result<Vec<AccessControlRule>, AuthzError> {
        self.replace_rules(&[(entity_type, entity_id.to_owned())], rules)
            .await?;
        self.rule_records(Some(entity_type), Some(entity_id)).await
    }

    pub async fn bulk_set_rules(
        &self,
        entities: &[(EntityKind, String)],
        rules: &[AccessControlRuleInput],
    ) -> Result<usize, AuthzError> {
        self.replace_rules(entities, rules).await?;
        Ok(entities.len())
    }

    async fn replace_rules(
        &self,
        entities: &[(EntityKind, String)],
        rules: &[AccessControlRuleInput],
    ) -> Result<(), AuthzError> {
        if entities.is_empty() {
            return Ok(());
        }
        let grants: Vec<RuleGrant<'_>> = rules
            .iter()
            .map(|rule| RuleGrant {
                rule_type: rule.rule_type.clone(),
                rule_value: &rule.rule_value,
                access: match rule.access {
                    AccessDecision::Allow => Access::Allow,
                    AccessDecision::Deny => Access::Deny,
                },
                justification: rule
                    .justification
                    .as_deref()
                    .map(str::trim)
                    .filter(|j| !j.is_empty()),
            })
            .collect();
        self.core
            .access
            .replace_entity_rules(entities, &grants, crate::authz::CONSOLE_SOURCE)
            .await
    }
}
