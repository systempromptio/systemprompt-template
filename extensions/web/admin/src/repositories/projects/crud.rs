//! Project rows: read, create, rename, delete.
//!
//! No system row and no delete refusal: a project is work attribution, and
//! deleting one cascades its membership away, which is what an admin removing
//! a finished project means.

use systemprompt_web_shared::ProjectId;

use crate::error::{AdminError, AdminResult};
use crate::repositories::{ProjectsRepository, RepoError};
use crate::types::projects::{
    CreateProjectRequest, ProjectRow, ProjectSummary, UpdateProjectRequest,
};

impl ProjectsRepository {
    pub async fn list_projects(&self) -> Result<Vec<ProjectRow>, sqlx::Error> {
        sqlx::query_as!(
            ProjectRow,
            r#"SELECT id AS "id: ProjectId", name, description, source FROM projects ORDER BY name"#
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn find_project(
        &self,
        project_id: &ProjectId,
    ) -> Result<Option<ProjectRow>, sqlx::Error> {
        sqlx::query_as!(
        ProjectRow,
        r#"SELECT id AS "id: ProjectId", name, description, source FROM projects WHERE id = $1"#,
        project_id.as_str()
    )
    .fetch_optional(&self.pool)
    .await
    }

    pub async fn list_project_summaries(&self) -> Result<Vec<ProjectSummary>, RepoError> {
        let rows = sqlx::query!(
            r#"
        SELECT
            p.id AS "id!: ProjectId",
            p.name AS "name!",
            p.description,
            COALESCE(m.member_count, 0)::BIGINT AS "member_count!"
        FROM projects p
        LEFT JOIN (
            SELECT project_id, COUNT(*) AS member_count
            FROM user_projects GROUP BY project_id
        ) m ON m.project_id = p.id
        ORDER BY p.name
        "#
        )
        .fetch_all(&self.pool)
        .await?;
        #[cfg(feature = "gateway")]
        let usage = self.get_project_usage_30d().await?;
        Ok(rows
            .into_iter()
            .map(|r| ProjectSummary {
                #[cfg(feature = "gateway")]
                usage: usage.get(r.id.as_str()).copied().unwrap_or_default(),
                id: r.id,
                name: r.name,
                description: r.description,
                member_count: r.member_count,
            })
            .collect())
    }

    // Why: the thirty-day gateway figures, keyed by project, in the builds that
    // link the gateway member.
    #[cfg(feature = "gateway")]
    async fn get_project_usage_30d(
        &self,
    ) -> Result<std::collections::HashMap<String, crate::types::Usage30d>, RepoError> {
        let members = sqlx::query!(
            r#"SELECT project_id AS "project_id!", user_id AS "user_id!" FROM user_projects"#
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.project_id, r.user_id))
        .collect::<Vec<_>>();
        crate::repositories::usage_30d_by_scope(&self.core, members).await
    }

    pub async fn insert_project(
        &self,
        req: &CreateProjectRequest,
        source: &str,
    ) -> AdminResult<ProjectRow> {
        if self.find_project(&req.id).await?.is_some() {
            return Err(AdminError::Conflict(format!(
                "Project {} already exists",
                req.id
            )));
        }
        sqlx::query_as!(
            ProjectRow,
            r#"INSERT INTO projects (id, name, description, source) VALUES ($1, $2, $3, $4)
         RETURNING id AS "id: ProjectId", name, description, source"#,
            req.id.as_str(),
            req.name,
            req.description.as_deref(),
            source
        )
        .fetch_one(&self.pool)
        .await
        .map_err(AdminError::from)
    }

    pub async fn update_project(
        &self,
        project_id: &ProjectId,
        req: &UpdateProjectRequest,
    ) -> AdminResult<ProjectRow> {
        sqlx::query_as!(
            ProjectRow,
            r#"UPDATE projects SET name = COALESCE($2, name),
         description = COALESCE($3, description), updated_at = CURRENT_TIMESTAMP
         WHERE id = $1 RETURNING id AS "id: ProjectId", name, description, source"#,
            project_id.as_str(),
            req.name.as_deref(),
            req.description.as_deref()
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AdminError::NotFound(format!("Project {project_id} not found")))
    }

    pub async fn delete_project(&self, project_id: &ProjectId) -> AdminResult<()> {
        let deleted = sqlx::query!("DELETE FROM projects WHERE id = $1", project_id.as_str())
            .execute(&self.pool)
            .await?;
        if deleted.rows_affected() == 0 {
            return Err(AdminError::NotFound(format!(
                "Project {project_id} not found"
            )));
        }
        Ok(())
    }
}
