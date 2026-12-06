//! Writes the declared set into the database — the only path by which
//! `rules.yaml` ever reaches the rule table — through core's
//! `AccessControlRepository`.
//!
//! Boot calls it once, on an empty table. After that it runs only when an
//! administrator presses a button on `/admin/sync`, in one of
//! two modes: *insert only* adds what the file declares and the database
//! lacks; *overwrite* additionally corrects rows the two disagree on and
//! deletes rows the file does not declare: every undeclared row on an entity
//! it names, and every row this file itself wrote on an entity it has since
//! dropped, after which an entity this file wrote and no longer names is
//! retired once no rule is left on it. Neither mode touches the `user` band,
//! and rows the console or a bundle wrote on an entity the file does not
//! mention are left alone.

use std::str::FromStr;

use systemprompt::governance::authz::{
    EntityChanges, EntityKind, EntityRetirement, RuleType, SERVICES_SOURCE as YAML_SOURCE,
    UpsertRuleParams,
};
use systemprompt::identifiers::RuleId;

use super::declared::{DeclaredEntity, DeclaredRule, DeclaredSet};
use super::drift::{EntityDefaultRow, compute_drift};
use super::rules::{list_band_rules, list_entity_defaults};
pub use crate::repositories::sync::plane::{ApplyOutcome, EntityScope, SyncMode};
use crate::repositories::{AclRepository, RepoError};

// Why: the `source` stamped on entity rows this module writes.
pub const RULES_SOURCE: &str = "code:services/access-control/rules.yaml";

fn kind(entity_type: &str) -> Result<EntityKind, RepoError> {
    EntityKind::from_str(entity_type)
        .map_err(|e| RepoError::Authz(systemprompt::governance::authz::AuthzError::from(e)))
}

impl AclRepository {
    pub async fn apply_sync(
        &self,
        declared: &DeclaredSet,
        mode: SyncMode,
    ) -> Result<ApplyOutcome, RepoError> {
        self.apply_sync_scoped(declared, mode, EntityScope::All)
            .await
    }

    // Why: both sides of the diff are narrowed to the scope before drift is
    // computed, so an overwrite scoped to one marketplace cannot see — let alone
    // delete — a row on any other entity as an orphan.
    pub async fn apply_sync_scoped(
        &self,
        declared: &DeclaredSet,
        mode: SyncMode,
        scope: EntityScope<'_>,
    ) -> Result<ApplyOutcome, RepoError> {
        let rules: Vec<_> = list_band_rules(&self.pool)
            .await?
            .into_iter()
            .filter(|r| scope.admits(&r.entity_type, &r.entity_id))
            .collect();
        let entities: Vec<_> = list_entity_defaults(&self.pool)
            .await?
            .into_iter()
            .filter(|e| scope.admits(&e.entity_type, &e.entity_id))
            .collect();
        let declared = scoped_declared(declared, scope);
        let drift = compute_drift(&declared, &rules, &entities);

        let mut outcome = ApplyOutcome::default();
        for entity in &drift.entities_missing {
            self.upsert_entity(entity).await?;
            outcome.entities_inserted += 1;
        }
        if mode == SyncMode::Overwrite {
            for changed in &drift.default_changed {
                let entity =
                    &declared.entities[&(changed.entity_type.clone(), changed.entity_id.clone())];
                self.upsert_entity(entity).await?;
                outcome.entities_updated += 1;
            }
        }
        for rule in &drift.missing_in_db {
            self.upsert_rule(rule).await?;
            outcome.inserted += 1;
        }
        if mode == SyncMode::Overwrite {
            for changed in &drift.changed {
                if let Some(rule) = declared.rules.get(&changed.key) {
                    self.upsert_rule(rule).await?;
                }
            }
            outcome.updated = drift.changed.len();
            for orphan in drift.only_in_db.iter().filter(|o| o.retire) {
                if orphan.row.rule_type != RuleType::USER.as_str()
                    && self
                        .core
                        .access
                        .delete_rule(&RuleId::new(&orphan.row.id))
                        .await?
                {
                    outcome.deleted += 1;
                }
            }
            outcome.entities_retired = self.retire_dropped(&declared, &entities).await?;
        }
        Ok(outcome)
    }

    async fn retire_dropped(
        &self,
        declared: &DeclaredSet,
        entities: &[EntityDefaultRow],
    ) -> Result<usize, RepoError> {
        let mut changes = EntityChanges::default();
        for entity in entities.iter().filter(|e| {
            e.source == RULES_SOURCE
                && !declared
                    .entities
                    .contains_key(&(e.entity_type.clone(), e.entity_id.clone()))
        }) {
            changes.entity_retirements.push(EntityRetirement {
                kind: kind(&entity.entity_type)?,
                entity_id: &entity.entity_id,
                source: RULES_SOURCE,
            });
        }
        if changes.entity_retirements.is_empty() {
            return Ok(0);
        }
        Ok(self
            .core
            .access
            .apply_entity_changes(&changes)
            .await?
            .entities_retired)
    }

    async fn upsert_entity(&self, entity: &DeclaredEntity) -> Result<(), RepoError> {
        Ok(self
            .core
            .access
            .upsert_entity(
                kind(&entity.entity_type)?,
                &entity.entity_id,
                entity.default_included,
                RULES_SOURCE,
            )
            .await?)
    }

    async fn upsert_rule(&self, rule: &DeclaredRule) -> Result<(), RepoError> {
        let written = self
            .core
            .access
            .upsert_rule(UpsertRuleParams {
                entity_type: kind(&rule.key.entity_type)?,
                entity_id: &rule.key.entity_id,
                rule_type: RuleType::from(rule.key.rule_type.as_str()),
                rule_value: &rule.key.rule_value,
                access: rule.access,
                justification: Some(&rule.justification),
                source: YAML_SOURCE,
            })
            .await?;
        self.set_rule_validity(written.id.as_str(), rule.valid_until)
            .await?;
        Ok(())
    }
}

// Why: a scoped apply reads the file's declaration for the admitted entities
// alone; `awaiting` and `owners` are decoration the write never reads.
fn scoped_declared(declared: &DeclaredSet, scope: EntityScope<'_>) -> DeclaredSet {
    DeclaredSet {
        entities: declared
            .entities
            .iter()
            .filter(|((kind, id), _)| scope.admits(kind, id))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        rules: declared
            .rules
            .iter()
            .filter(|(key, _)| scope.admits(&key.entity_type, &key.entity_id))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        awaiting: declared.awaiting.clone(),
        owners: declared.owners.clone(),
    }
}
