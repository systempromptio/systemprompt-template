//! Which marketplaces a group is entitled to.
//!
//! Entitlement is not a table of its own: it is an ordinary access-control
//! rule on the marketplace entity, keyed by the `group` subject dimension, so
//! the resolver that decides every other entity decides this one too. The
//! functions here are a projection of those rules onto the one question the
//! dashboard asks — which marketplaces this group may see.
//!
//! `default_included` is never touched. It is the marketplace's own answer
//! about the estate, set in its YAML, and flipping it from a group screen
//! would silently re-entitle every other group.

use systemprompt::governance::authz::{Access, AccessRule, EntityKind, RuleType, UpsertRuleParams};
use systemprompt::identifiers::{MarketplaceId, RuleId};
use systemprompt_web_shared::GroupId;

use crate::error::{AdminError, AdminResult};
use crate::repositories::{GroupsRepository, RepoError};

const GROUP_RULE_TYPE: &str = "group";
const JUSTIFICATION: &str = "admin:groups";

fn group_rule_type() -> AdminResult<RuleType> {
    RuleType::extension(GROUP_RULE_TYPE).map_err(AdminError::from)
}

impl GroupsRepository {
    // Why: the allow rules this group holds on marketplace entities, keyed by
    // the marketplace they grant.
    async fn group_marketplace_rules(
        &self,
        group_id: &GroupId,
    ) -> Result<Vec<(MarketplaceId, AccessRule)>, RepoError> {
        let access = &self.core.access;
        let ids: Vec<String> = access
            .list_entities(EntityKind::Marketplace)
            .await?
            .into_iter()
            .map(|e| e.id)
            .collect();
        let mut held: Vec<(MarketplaceId, AccessRule)> = access
            .list_rules_bulk(EntityKind::Marketplace, &ids)
            .await?
            .into_iter()
            .flat_map(|(entity, rules)| {
                rules
                    .into_iter()
                    .filter(|r| {
                        r.rule_type.to_string() == GROUP_RULE_TYPE
                            && r.rule_value == group_id.as_str()
                    })
                    .map(move |r| (MarketplaceId::new(entity.clone()), r))
            })
            .collect();
        held.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        Ok(held)
    }

    pub async fn list_group_marketplace_ids(
        &self,
        group_id: &GroupId,
    ) -> Result<Vec<MarketplaceId>, RepoError> {
        Ok(self
            .group_marketplace_rules(group_id)
            .await?
            .into_iter()
            .filter(|(_, r)| r.access == Access::Allow)
            .map(|(id, _)| id)
            .collect())
    }

    // Why: the caller sends the whole set it wants, so this reconciles rather
    // than diffs — listed marketplaces are upserted to allow, and this group's
    // rules on unlisted ones are deleted. Keeping one would leave an entitlement
    // the screen shows as absent.
    pub async fn set_group_marketplaces(
        &self,
        group_id: &GroupId,
        marketplace_ids: &[MarketplaceId],
    ) -> AdminResult<Vec<MarketplaceId>> {
        let rule_type = group_rule_type()?;
        let repo = &self.core.access;

        for marketplace_id in marketplace_ids {
            // Why: rules FK onto the entity catalogue, so a marketplace nobody
            // has touched yet has no row to hang a grant on. `ensure_entity`
            // inserts one at `default_included = false` and never overwrites an
            // existing flag, so it anchors the grant without widening anything.
            repo.ensure_entity(
                EntityKind::Marketplace,
                marketplace_id.as_str(),
                JUSTIFICATION,
            )
            .await
            .map_err(AdminError::internal)?;
            repo.upsert_rule(UpsertRuleParams {
                entity_type: EntityKind::Marketplace,
                entity_id: marketplace_id.as_str(),
                rule_type: rule_type.clone(),
                rule_value: group_id.as_str(),
                access: Access::Allow,
                justification: Some(JUSTIFICATION),
                source: crate::authz::CONSOLE_SOURCE,
            })
            .await
            .map_err(AdminError::internal)?;
        }

        let retired: Vec<RuleId> = self
            .group_marketplace_rules(group_id)
            .await?
            .into_iter()
            .filter(|(id, _)| !marketplace_ids.contains(id))
            .map(|(_, r)| r.id)
            .collect();
        for rule in retired {
            repo.delete_rule(&rule).await?;
        }

        self.list_group_marketplace_ids(group_id)
            .await
            .map_err(AdminError::from)
    }
}
