//! The whole rule ledger, joined to the catalog entity each rule names, read
//! through core's `AccessControlRepository` and joined in Rust to the
//! template's validity windows.
//!
//! Read whole rather than paged: the filters and the sort the page offers are
//! over four columns, and a rule set that outgrows [`RULE_CAP`] is a
//! configuration to fix rather than a page to scroll. The cap is reported to
//! the caller so the page can say the listing is short.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use systemprompt::governance::authz::{
    Access, AccessControlRepository, EntityKind, RuleRecord, RuleType,
};

use super::drift::{BandRuleRow, EntityDefaultRow};
use crate::repositories::{AclRepository, RepoError};
use crate::types::access_control::AccessDecision;

// Why: Every rule the page will ever render in one read.
pub const RULE_CAP: i64 = 1000;

// Why: entity kinds whose rules another file projects — each inbound Slack
// app's `authz.allowed_roles` (`services/slack/*.yaml`, see
// `config::slack_acl`) and core's Teams twin. `rules.yaml` never declares
// them, so the drift engine, the seed and the export leave their rows out
// rather than report them as orphans an overwrite would delete.
pub const EXTERNALLY_PROJECTED_KINDS: [EntityKind; 2] =
    [EntityKind::SlackWorkspace, EntityKind::TeamsTenant];

/// One `access_control_rules` row with the entity context it needs.
#[derive(Debug, Clone)]
pub struct LedgerRuleRow {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub rule_type: String,
    pub rule_value: String,
    pub access: AccessDecision,
    pub justification: Option<String>,
    pub source: String,
    pub default_included: bool,
    pub entity_source: Option<String>,
    pub valid_until: Option<DateTime<Utc>>,
}

async fn validity(pool: &PgPool) -> Result<HashMap<String, DateTime<Utc>>, RepoError> {
    Ok(
        sqlx::query!("SELECT rule_id, valid_until FROM access_control_rule_validity")
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|r| (r.rule_id, r.valid_until))
            .collect(),
    )
}

async fn band_records(access: &AccessControlRepository) -> Result<Vec<RuleRecord>, RepoError> {
    Ok(access
        .list_rule_records(None, None)
        .await?
        .into_iter()
        .filter(|r| {
            r.rule.rule_type != RuleType::USER && !EXTERNALLY_PROJECTED_KINDS.contains(&r.kind)
        })
        .collect())
}

// Why: Every non-user rule, uncapped: the drift engine must see the whole
// table or a missing row looks like a deletion.
pub async fn list_band_rules(pool: &PgPool) -> Result<Vec<BandRuleRow>, RepoError> {
    let access = AccessControlRepository::from_pool(Arc::new(pool.clone()));
    let windows = validity(pool).await?;
    Ok(band_records(&access)
        .await?
        .into_iter()
        .map(|r| {
            let id = r.rule.id.to_string();
            BandRuleRow {
                valid_until: windows.get(&id).copied(),
                id,
                entity_type: r.kind.as_str().to_owned(),
                entity_id: r.entity_id,
                rule_type: r.rule.rule_type.to_string(),
                rule_value: r.rule.rule_value,
                access: r.rule.access,
                justification: r.rule.justification,
                source: r.source,
            }
        })
        .collect())
}

// Why: Every catalogued entity with its default, for the drift engine.
pub async fn list_entity_defaults(pool: &PgPool) -> Result<Vec<EntityDefaultRow>, RepoError> {
    let access = AccessControlRepository::from_pool(Arc::new(pool.clone()));
    let mut out = Vec::new();
    for kind in EntityKind::ALL
        .iter()
        .filter(|k| !EXTERNALLY_PROJECTED_KINDS.contains(k))
    {
        out.extend(
            access
                .list_entities(*kind)
                .await?
                .into_iter()
                .map(|e| EntityDefaultRow {
                    entity_type: kind.as_str().to_owned(),
                    entity_id: e.id,
                    default_included: e.default_included,
                    source: e.source,
                }),
        );
    }
    out.sort_by(|a, b| (&a.entity_type, &a.entity_id).cmp(&(&b.entity_type, &b.entity_id)));
    Ok(out)
}

impl AclRepository {
    pub async fn list_ledger_rules(&self) -> Result<Vec<LedgerRuleRow>, RepoError> {
        let access = &self.core.access;
        let mut entities: HashMap<(EntityKind, String), (bool, String)> = HashMap::new();
        for kind in EntityKind::ALL {
            for e in access.list_entities(*kind).await? {
                entities.insert((*kind, e.id), (e.default_included, e.source));
            }
        }
        let windows = validity(&self.pool).await?;
        Ok(access
            .list_rule_records(None, None)
            .await?
            .into_iter()
            .take(usize::try_from(RULE_CAP).unwrap_or(usize::MAX))
            .map(|r| {
                let id = r.rule.id.to_string();
                let entity = entities.get(&(r.kind, r.entity_id.clone()));
                LedgerRuleRow {
                    valid_until: windows.get(&id).copied(),
                    id,
                    entity_type: r.kind.as_str().to_owned(),
                    entity_id: r.entity_id,
                    rule_type: r.rule.rule_type.to_string(),
                    rule_value: r.rule.rule_value,
                    access: match r.rule.access {
                        Access::Allow => AccessDecision::Allow,
                        Access::Deny => AccessDecision::Deny,
                    },
                    justification: r.rule.justification,
                    source: r.source,
                    default_included: entity.is_some_and(|(open, _)| *open),
                    entity_source: entity.map(|(_, source)| source.clone()),
                }
            })
            .collect())
    }

    // Why: Entities that grant everyone whatever no rule denies.
    pub async fn count_open_entities(&self) -> Result<i64, RepoError> {
        let mut open = 0;
        for kind in EntityKind::ALL {
            let entities = self.core.access.list_entities(*kind).await?;
            open += entities.iter().filter(|e| e.default_included).count();
        }
        Ok(i64::try_from(open).unwrap_or(i64::MAX))
    }

    // Why: Whether the seed has anything to seed. Per-person overrides do not
    // count: a fresh install with one user override is still an unseeded install.
    pub async fn count_band_rules(&self) -> Result<i64, RepoError> {
        let rules = band_records(&self.core.access).await?;
        Ok(i64::try_from(rules.len()).unwrap_or(i64::MAX))
    }

    pub async fn list_band_rules(&self) -> Result<Vec<BandRuleRow>, RepoError> {
        list_band_rules(&self.pool).await
    }

    pub async fn list_entity_defaults(&self) -> Result<Vec<EntityDefaultRow>, RepoError> {
        list_entity_defaults(&self.pool).await
    }
}
