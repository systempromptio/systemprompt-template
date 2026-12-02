//! The one membership CTE every scoped query is built on.
//!
//! Three bound parameters decide it: `$1` is the container kind (`'group'` or
//! `'project'`), `$2` is whether attribution is exclusive and `$3` is core's
//! people, from which `user_groups_of` derives `unassigned`. Nothing is
//! interpolated, so every statement built through `scoped_query` and
//! `scoped_query_as` is a static string the `sqlx` macros verify against the
//! live schema, and a caller's tail starts its own placeholders at `$4`.
//!
//! Member attribution reads full membership: a person in two groups appears
//! under both, so the group totals overlap and deliberately do not sum to the
//! instance total. Exclusive attribution reads `user_scope_defaults` instead,
//! where each person holds one primary group and one primary project, so the
//! totals partition the instance. A person with no default row is in neither
//! and belongs to the unattributed bucket, which every instance-wide
//! breakdown reports rather than drops.

use systemprompt::identifiers::UserId;

use super::{Attribution, ScopeTarget};
use crate::repositories::ScopeRepository;

// Why: the id every instance-wide breakdown files traffic under when it
// attributes to nobody — a rejected request with no user, a non-user actor, or
// a person no primary container covers.
pub const UNATTRIBUTED: &str = "unattributed";

#[macro_export]
macro_rules! scoped_query {
    ($tail:literal, $($args:tt)*) => {
        $crate::scoped_query!(@query query, [], $tail, $($args)*)
    };
    (@as $row:path, $tail:literal, $($args:tt)*) => {
        $crate::scoped_query!(@query query_as, [$row,], $tail, $($args)*)
    };
    (@query $query:ident, [$($row:tt)*], $tail:literal, $($args:tt)*) => {
        sqlx::$query!(
            $($row)*
            "WITH membership AS (
                 SELECT ug.user_id, ug.group_id AS scope_id
                   FROM user_groups_of($3) ug
                  WHERE $1::TEXT = 'group' AND NOT $2::BOOLEAN
                 UNION
                 SELECT pm.user_id, pm.project_id AS scope_id
                   FROM project_members pm
                  WHERE $1::TEXT = 'project' AND NOT $2::BOOLEAN
                 UNION
                 SELECT d.user_id, d.primary_group_id AS scope_id
                   FROM user_scope_defaults d
                  WHERE $1::TEXT = 'group' AND $2::BOOLEAN
                    AND d.primary_group_id IS NOT NULL
                 UNION
                 SELECT d.user_id, d.primary_project_id AS scope_id
                   FROM user_scope_defaults d
                  WHERE $1::TEXT = 'project' AND $2::BOOLEAN
                    AND d.primary_project_id IS NOT NULL
             ) " + $tail,
            $($args)*
        )
    };
}

impl ScopeRepository {
    pub async fn list_scope_user_ids(
        &self,
        target: ScopeTarget<'_>,
        attribution: Attribution,
    ) -> Result<Vec<UserId>, crate::repositories::RepoError> {
        let people = self.core.person_ids(None).await?;
        let rows = scoped_query!(
            r#"SELECT m.user_id AS "user_id!: UserId" FROM membership m WHERE m.scope_id = $4"#,
            target.kind().as_str(),
            attribution.is_exclusive(),
            &people,
            target.id()
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|row| row.user_id).collect())
    }

    pub async fn get_subject_scope(
        &self,
        request: &super::ScopeRequest,
    ) -> Result<super::SubjectScope, crate::repositories::RepoError> {
        let started = std::time::Instant::now();
        let result = self.resolve_subject_scope(request).await;
        tracing::debug!(
            scope_ms = started.elapsed().as_secs_f64() * 1000.0,
            "dashboard scope resolved"
        );
        result
    }

    async fn resolve_subject_scope(
        &self,
        request: &super::ScopeRequest,
    ) -> Result<super::SubjectScope, crate::repositories::RepoError> {
        let groups = request.group_filter();
        if groups.is_none() && request.project.is_none() {
            return Ok(super::SubjectScope::All);
        }

        let people = self.core.person_ids(None).await?;
        let ids = sqlx::query_scalar!(
            r#"SELECT u.id AS "id!"
           FROM UNNEST($3::TEXT[]) AS u(id)
           WHERE ($1::TEXT[] IS NULL OR EXISTS (
                     SELECT 1 FROM user_groups_of($3) ug
                     WHERE ug.user_id = u.id AND ug.group_id = ANY($1)))
             AND ($2::TEXT IS NULL OR EXISTS (
                     SELECT 1 FROM project_members pm
                     WHERE pm.user_id = u.id AND pm.project_id = $2))"#,
            groups.as_deref(),
            request.project.as_deref(),
            &people
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(super::SubjectScope::Users(ids))
    }
}
