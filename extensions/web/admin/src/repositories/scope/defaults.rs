//! Each person's primary group and project — the key exclusive attribution
//! counts by.
//!
//! The automatic rule is the same on both sides: among the containers a person
//! belongs to, prefer one the directory placed them in, then the one with the
//! most members, then the alphabetically first id. Recomputation rewrites only
//! the rows it decided itself: an operator's `manual` row survives every run,
//! and is the only way to override the rule.

use crate::repositories::ScopeRepository;
use serde::{Deserialize, Serialize};
use systemprompt::identifiers::UserId;
use systemprompt_web_shared::{GroupId, ProjectId};

/// One person's attribution key, with who decided it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScopeDefaults {
    pub primary_group_id: Option<GroupId>,
    pub primary_project_id: Option<ProjectId>,
    pub source: String,
}

impl ScopeRepository {
    pub async fn find_scope_defaults(
        &self,
        user_id: &UserId,
    ) -> Result<Option<ScopeDefaults>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT primary_group_id AS "primary_group_id: GroupId",
                  primary_project_id AS "primary_project_id: ProjectId", source
           FROM user_scope_defaults WHERE user_id = $1"#,
            user_id.as_str()
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|row| ScopeDefaults {
            primary_group_id: row.primary_group_id,
            primary_project_id: row.primary_project_id,
            source: row.source,
        }))
    }

    pub async fn set_scope_defaults(
        &self,
        user_id: &UserId,
        primary_group_id: Option<&GroupId>,
        primary_project_id: Option<&ProjectId>,
    ) -> Result<ScopeDefaults, sqlx::Error> {
        let row = sqlx::query!(
            r#"INSERT INTO user_scope_defaults
               (user_id, primary_group_id, primary_project_id, source, updated_at)
           VALUES ($1, $2, $3, 'manual', NOW())
           ON CONFLICT (user_id) DO UPDATE SET
               primary_group_id = EXCLUDED.primary_group_id,
               primary_project_id = EXCLUDED.primary_project_id,
               source = 'manual',
               updated_at = NOW()
           RETURNING primary_group_id AS "primary_group_id: GroupId",
                     primary_project_id AS "primary_project_id: ProjectId", source"#,
            user_id.as_str(),
            primary_group_id.map(GroupId::as_str),
            primary_project_id.map(ProjectId::as_str)
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(ScopeDefaults {
            primary_group_id: row.primary_group_id,
            primary_project_id: row.primary_project_id,
            source: row.source,
        })
    }

    pub async fn recompute_scope_defaults(&self) -> Result<u64, sqlx::Error> {
        self.recompute(None).await
    }

    // Why: a directory sign-in rewrites one person's memberships, and waiting for
    // the hourly pass would leave them unattributed until it runs — on a fresh
    // install, that is an estate reading zero for an hour.
    pub async fn recompute_scope_defaults_for_user(
        &self,
        user_id: &UserId,
    ) -> Result<u64, sqlx::Error> {
        self.recompute(Some(user_id)).await
    }

    async fn recompute(&self, user_id: Option<&UserId>) -> Result<u64, sqlx::Error> {
        let written = sqlx::query!(
            r"INSERT INTO user_scope_defaults
              (user_id, primary_group_id, primary_project_id, source, updated_at)
          SELECT u.id,
                 (SELECT ug.group_id
                    FROM user_groups ug
                   WHERE ug.user_id = u.id
                   ORDER BY EXISTS (
                                SELECT 1 FROM group_members gm
                                WHERE gm.group_id = ug.group_id
                                  AND gm.user_id = ug.user_id
                                  AND gm.source = 'adfs') DESC,
                            (SELECT COUNT(DISTINCT x.user_id)
                               FROM user_groups x
                              WHERE x.group_id = ug.group_id) DESC,
                            ug.group_id
                   LIMIT 1),
                 (SELECT pm.project_id
                    FROM project_members pm
                   WHERE pm.user_id = u.id
                   ORDER BY (pm.source = 'adfs') DESC,
                            (SELECT COUNT(DISTINCT y.user_id)
                               FROM project_members y
                              WHERE y.project_id = pm.project_id) DESC,
                            pm.project_id
                   LIMIT 1),
                 'auto', NOW()
          FROM users u
          WHERE NOT ('anonymous' = ANY(u.roles))
            AND ($1::TEXT IS NULL OR u.id = $1)
          ON CONFLICT (user_id) DO UPDATE SET
              primary_group_id = EXCLUDED.primary_group_id,
              primary_project_id = EXCLUDED.primary_project_id,
              updated_at = NOW()
          WHERE user_scope_defaults.source = 'auto'",
            user_id.map(UserId::as_str)
        )
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(written)
    }
}

impl ScopeRepository {
    pub async fn count_unkeyed_people(&self) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT COUNT(*)::BIGINT AS "count!"
           FROM users u
           WHERE NOT ('anonymous' = ANY(u.roles))
             AND NOT EXISTS (
                 SELECT 1 FROM user_scope_defaults d
                 WHERE d.user_id = u.id AND d.primary_group_id IS NOT NULL)"#
        )
        .fetch_one(&self.pool)
        .await
    }
}
