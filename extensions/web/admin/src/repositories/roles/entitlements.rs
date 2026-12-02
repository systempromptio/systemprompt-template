//! What each role opens: the access-control rules written at the `role`
//! band, with the catalog entity's default.
//!
//! `default_included` rides along because it decides what an *absent* rule
//! means — an entity open by default grants everyone whatever no rule denies,
//! so a role card listing only its allows would overstate how closed the
//! entity is.


use std::collections::HashMap;

use systemprompt::governance::authz::EntityKind;

use crate::repositories::{RepoError, RolesRepository};
use crate::types::access_control::AccessDecision;

/// One entity one role reaches, or is denied.
#[derive(Debug, Clone)]
pub struct RoleEntitlementRow {
    pub role: String,
    pub entity_type: String,
    pub entity_id: String,
    pub access: AccessDecision,
    pub default_included: bool,
}

impl RolesRepository {
    pub async fn list_role_entitlements(
        &self,
        limit: i64,
    ) -> Result<Vec<RoleEntitlementRow>, RepoError> {
        let access = &self.core.access;
        let mut defaults: HashMap<(String, String), bool> = HashMap::new();
        for kind in EntityKind::ALL {
            for entity in access.list_entities(*kind).await? {
                defaults.insert(
                    (kind.as_str().to_owned(), entity.id),
                    entity.default_included,
                );
            }
        }
        let mut rows: Vec<RoleEntitlementRow> = access
            .list_role_rules_for_export()
            .await?
            .into_iter()
            .filter_map(|r| {
                Some(RoleEntitlementRow {
                    default_included: defaults
                        .get(&(r.entity_type.clone(), r.entity_id.clone()))
                        .copied()
                        .unwrap_or(false),
                    access: AccessDecision::try_from(r.access).ok()?,
                    role: r.rule_value,
                    entity_type: r.entity_type,
                    entity_id: r.entity_id,
                })
            })
            .collect();
        rows.sort_by(|a, b| {
            a.role
                .cmp(&b.role)
                .then_with(|| a.entity_type.cmp(&b.entity_type))
                .then_with(|| a.entity_id.cmp(&b.entity_id))
        });
        rows.truncate(usize::try_from(limit).unwrap_or(0));
        Ok(rows)
    }
}
