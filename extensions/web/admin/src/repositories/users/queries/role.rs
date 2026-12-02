//! The access profile a single user carries: their roles, their groups and
//! their projects.

use crate::repositories::{RepoError, UsersRepository};
use systemprompt::identifiers::UserId;

#[derive(Debug, Clone)]
pub struct UserAccessProfile {
    pub roles: Vec<String>,
    pub group_ids: Vec<String>,
    pub project_ids: Vec<String>,
}

impl UsersRepository {
    pub async fn find_user_access_profile(
        &self,
        user_id: &UserId,
    ) -> Result<Option<UserAccessProfile>, RepoError> {
        let Some(user) = self.core.users.find_by_id(user_id).await? else {
            return Ok(None);
        };
        let (group_ids, project_ids) = self.list_scope_ids(user_id).await?;
        Ok(Some(UserAccessProfile {
            roles: user.roles,
            group_ids,
            project_ids,
        }))
    }

    pub(crate) async fn list_scope_ids(
        &self,
        user_id: &UserId,
    ) -> Result<(Vec<String>, Vec<String>), RepoError> {
        let groups = sqlx::query_scalar!(
            r#"SELECT group_id AS "group_id!" FROM user_groups_of($2) WHERE user_id = $1 ORDER BY group_id"#,
            user_id.as_str(),
            &self.core.person_ids(Some(std::slice::from_ref(user_id))).await?
        )
        .fetch_all(&self.pool)
        .await?;
        let projects = sqlx::query_scalar!(
            r#"SELECT project_id AS "project_id!" FROM user_projects WHERE user_id = $1 ORDER BY project_id"#,
            user_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?;
        Ok((groups, projects))
    }
}
