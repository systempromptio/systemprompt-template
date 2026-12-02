//! Project membership, with the same two-writer rule groups have: the
//! directory replaces its own rows at every sign-in, manual rows survive.

use chrono::{DateTime, Utc};
use systemprompt::identifiers::UserId;
use systemprompt_web_shared::ProjectId;

use crate::error::{AdminError, AdminResult};
use crate::repositories::ProjectsRepository;
use crate::types::projects::ProjectMemberRow;

impl ProjectsRepository {
    pub async fn list_project_members(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<ProjectMemberRow>, crate::repositories::RepoError> {
        let mut rows = sqlx::query_as!(
            ProjectMemberRow,
            r#"
        SELECT
            pm.user_id AS "user_id!: UserId",
            NULL::TEXT AS "display_name?",
            NULL::TEXT AS "email?",
            ARRAY_AGG(DISTINCT pm.source) AS "sources!",
            COALESCE(
                ARRAY_AGG(DISTINCT pm.source_ad_group)
                    FILTER (WHERE pm.source_ad_group IS NOT NULL),
                ARRAY[]::TEXT[]
            ) AS "source_ad_groups!",
            MIN(pm.valid_until) FILTER (WHERE pm.source = 'manual') AS "valid_until?"
        FROM project_members pm
        WHERE pm.project_id = $1
          AND pm.revoked_at IS NULL AND pm.valid_from <= CURRENT_TIMESTAMP
          AND (pm.valid_until IS NULL OR pm.valid_until > CURRENT_TIMESTAMP)
        GROUP BY pm.user_id
        "#,
            project_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?;
        crate::repositories::attach_member_identity(
            &self.core,
            &mut rows,
            |r| &r.user_id,
            |r, u| {
                r.display_name.clone_from(&u.display_name);
                r.email = Some(u.email.clone());
            },
        )
        .await?;
        Ok(rows)
    }

    pub async fn list_project_ids_for_user(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<ProjectId>, sqlx::Error> {
        sqlx::query_scalar!(
        r#"SELECT project_id AS "project_id!: ProjectId" FROM user_projects WHERE user_id = $1 ORDER BY project_id"#,
        user_id.as_str()
    )
    .fetch_all(&self.pool)
    .await
    }

    pub async fn count_project_members(&self, project_id: &ProjectId) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT COUNT(*)::BIGINT AS "count!"
           FROM user_projects WHERE project_id = $1"#,
            project_id.as_str()
        )
        .fetch_one(&self.pool)
        .await
    }

    // Why: same revive-on-conflict rule as `groups::members::insert_group_member`.
    pub async fn insert_project_member(
        &self,
        project_id: &ProjectId,
        user_id: &UserId,
        granted_by: &UserId,
        valid_until: Option<DateTime<Utc>>,
    ) -> AdminResult<()> {
        let inserted = sqlx::query!(
            "INSERT INTO project_members (project_id, user_id, source, granted_by, valid_until)
         VALUES ($1, $2, 'manual', $3, $4)
         ON CONFLICT (project_id, user_id, source) DO UPDATE
            SET granted_by = EXCLUDED.granted_by,
                valid_from = CURRENT_TIMESTAMP,
                valid_until = EXCLUDED.valid_until,
                revoked_at = NULL
          WHERE project_members.revoked_at IS NOT NULL",
            project_id.as_str(),
            user_id.as_str(),
            granted_by.as_str(),
            valid_until
        )
        .execute(&self.pool)
        .await?;
        if inserted.rows_affected() == 0 {
            return Err(AdminError::Conflict(format!(
                "User {user_id} is already a manual member of {project_id}"
            )));
        }
        Ok(())
    }

    pub async fn delete_project_member(
        &self,
        project_id: &ProjectId,
        user_id: &UserId,
    ) -> AdminResult<()> {
        let sources = sqlx::query_scalar!(
            r#"SELECT source AS "source!" FROM project_members
           WHERE project_id = $1 AND user_id = $2 AND revoked_at IS NULL"#,
            project_id.as_str(),
            user_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?;

        if sources.is_empty() {
            return Err(AdminError::NotFound(format!(
                "User {user_id} is not a member of {project_id}"
            )));
        }
        if !sources.iter().any(|s| s == "manual") {
            return Err(AdminError::Conflict(format!(
                "User {user_id} is in {project_id} through the directory; remove them from the AD group"
            )));
        }
        sqlx::query!(
        "DELETE FROM project_members WHERE project_id = $1 AND user_id = $2 AND source = 'manual'",
        project_id.as_str(),
        user_id.as_str()
    )
    .execute(&self.pool)
    .await?;
        Ok(())
    }

    pub async fn replace_directory_project_memberships(
        &self,
        user_id: &UserId,
        ad_groups: &[String],
    ) -> Result<(), crate::repositories::RepoError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!(
            "DELETE FROM project_members WHERE user_id = $1 AND source = 'adfs'",
            user_id.as_str()
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "INSERT INTO project_members (project_id, user_id, source, source_ad_group)
         SELECT m.project_id, $1, 'adfs', m.ad_group FROM project_ad_mappings m
         WHERE m.ad_group = ANY($2) ON CONFLICT DO NOTHING",
            user_id.as_str(),
            ad_groups
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        crate::repositories::ScopeRepository {
            pool: self.pool.clone(),
            core: std::sync::Arc::clone(&self.core),
        }
        .recompute_scope_defaults_for_user(user_id)
        .await?;
        Ok(())
    }
}
