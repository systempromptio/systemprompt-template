//! The *overwrite from code* projection of `services/web/config/groups.yaml`.
//!
//! Upserts the groups and projects the installation ships with, and the AD
//! group mappings that place a signing-in user in them. Rows written here
//! carry `source = 'yaml'`; dashboard-created rows carry `source =
//! 'dashboard'` and are never touched. It runs when the groups plane seeds
//! an empty database at boot and when an administrator chooses *Overwrite
//! from code* on `/admin/sync` — never on an ordinary restart, which only
//! compares. Members are not in the file and are never written here.
//!
//! Reconciliation is deliberately asymmetric. Mappings are fully reconciled —
//! a mapping dropped from the file is dropped from the DB, or a group removed
//! from the directory would keep enrolling people forever. Groups and projects
//! themselves are only ever upserted: they own membership, usage history and
//! access rules, and deleting one because an editor removed six lines from a
//! YAML file would cascade all of that away. Removing a group is a dashboard
//! act, taken deliberately, with the member list in front of you.

use systemprompt_web_shared::error::MarketplaceError;

use super::groups_yaml_types::{GroupsDoc, GroupsLoadReport, MemberSetDef};
use crate::repositories::ConfigRepository;

pub const GROUPS_FILE: &str = "web/config/groups.yaml";

impl ConfigRepository {
    // Why: the projection takes a parsed document rather than a path, so the
    // file on disk and an uploaded `groups.yaml` (an import preview's overwrite)
    // land exactly the same way.
    pub async fn apply_groups_doc(
        &self,
        doc: &GroupsDoc,
    ) -> Result<GroupsLoadReport, MarketplaceError> {
        let mut report = GroupsLoadReport::default();
        doc.validate()
            .map_err(|e| MarketplaceError::config_file(GROUPS_FILE, e))?;

        for def in &doc.groups {
            self.upsert_group(def).await?;
            report.groups += 1;
        }
        for def in &doc.projects {
            self.upsert_project(def).await?;
            report.projects += 1;
        }

        report.mappings = self.reconcile_group_mappings(&doc.groups).await?
            + self.reconcile_project_mappings(&doc.projects).await?;

        tracing::info!(
            groups = report.groups,
            projects = report.projects,
            mappings = report.mappings,
            "bootstrap_groups_loaded"
        );
        Ok(report)
    }

    // Why: name and description only. `source` is set on insert and left alone on
    // conflict, so a group an operator created in the dashboard and later added to
    // the file keeps its dashboard provenance rather than becoming YAML-owned and
    // exposed to the mapping reconciliation below.
    //
    // Why: groups and projects get one function each rather than one function
    // taking the table name. A statement the `sqlx` macros verify has to be a
    // literal, and a table name threaded through a parameter is exactly the shape
    // that keeps a query out of the compiler's reach.
    async fn upsert_group(&self, def: &MemberSetDef) -> Result<(), MarketplaceError> {
        sqlx::query!(
            "INSERT INTO groups (id, name, description, source)
         VALUES ($1, $2, $3, 'yaml') ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name,
         description = EXCLUDED.description, updated_at = CURRENT_TIMESTAMP",
            def.id,
            def.name,
            def.description.as_deref()
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn upsert_project(&self, def: &MemberSetDef) -> Result<(), MarketplaceError> {
        sqlx::query!(
            "INSERT INTO projects (id, name, description, source)
         VALUES ($1, $2, $3, 'yaml') ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name,
         description = EXCLUDED.description, updated_at = CURRENT_TIMESTAMP",
            def.id,
            def.name,
            def.description.as_deref()
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn reconcile_group_mappings(
        &self,
        defs: &[MemberSetDef],
    ) -> Result<usize, MarketplaceError> {
        let (ad_groups, ids) = mapping_pairs(defs);
        sqlx::query!(
            "INSERT INTO group_ad_mappings (ad_group, group_id, source)
         SELECT a, i, 'yaml' FROM UNNEST($1::TEXT[], $2::TEXT[]) AS m(a, i)
         ON CONFLICT (ad_group, group_id) DO NOTHING",
            &ad_groups,
            &ids
        )
        .execute(&self.pool)
        .await?;
        sqlx::query!(
            "DELETE FROM group_ad_mappings WHERE source = 'yaml'
         AND (ad_group, group_id) NOT IN
         (SELECT a, i FROM UNNEST($1::TEXT[], $2::TEXT[]) AS kept(a, i))",
            &ad_groups,
            &ids
        )
        .execute(&self.pool)
        .await?;
        Ok(ad_groups.len())
    }

    async fn reconcile_project_mappings(
        &self,
        defs: &[MemberSetDef],
    ) -> Result<usize, MarketplaceError> {
        let (ad_groups, ids) = mapping_pairs(defs);
        sqlx::query!(
            "INSERT INTO project_ad_mappings (ad_group, project_id, source)
         SELECT a, i, 'yaml' FROM UNNEST($1::TEXT[], $2::TEXT[]) AS m(a, i)
         ON CONFLICT (ad_group, project_id) DO NOTHING",
            &ad_groups,
            &ids
        )
        .execute(&self.pool)
        .await?;
        sqlx::query!(
            "DELETE FROM project_ad_mappings WHERE source = 'yaml'
         AND (ad_group, project_id) NOT IN
         (SELECT a, i FROM UNNEST($1::TEXT[], $2::TEXT[]) AS kept(a, i))",
            &ad_groups,
            &ids
        )
        .execute(&self.pool)
        .await?;
        Ok(ad_groups.len())
    }
}


// Why: the mappings arrive as one row per AD group per member set, so the
// pairs are flattened into two parallel arrays and unnested back into rows.
// One round trip whatever the file's size.
fn mapping_pairs(defs: &[MemberSetDef]) -> (Vec<String>, Vec<String>) {
    let mut ad_groups = Vec::new();
    let mut ids = Vec::new();
    for def in defs {
        for ad_group in &def.ad_groups {
            ad_groups.push(ad_group.clone());
            ids.push(def.id.clone());
        }
    }
    (ad_groups, ids)
}
