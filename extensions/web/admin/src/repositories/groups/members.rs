//! Group membership, which has two writers that must not overwrite each
//! other.
//!
//! The directory replaces every `adfs` row at each sign-in — leaving an AD
//! group has to actually remove the membership — while `manual` rows an admin
//! added survive that replace. The primary key carries `source`, so both can
//! hold the same pair and a member row reports the set of sources behind it.
//!
//! Every read here is windowed: a row outside its `valid_from`/`valid_until`
//! or stamped `revoked_at` is not a membership. `user_groups_of` carries the
//! same predicate, so the two never disagree about who is in a group.

use crate::ids::GroupId;
use chrono::{DateTime, Utc};
use systemprompt::identifiers::UserId;

use crate::error::{AdminError, AdminResult};
use crate::repositories::GroupsRepository;
use crate::types::groups::MemberRow;

impl GroupsRepository {
    pub async fn list_group_members(
        &self,
        group_id: &GroupId,
    ) -> Result<Vec<MemberRow>, crate::repositories::RepoError> {
        let mut rows = sqlx::query_as!(
            MemberRow,
            r#"
        SELECT
            ug.user_id AS "user_id!: UserId",
            NULL::TEXT AS "display_name?",
            NULL::TEXT AS "email?",
            COALESCE(
                (SELECT ARRAY_AGG(DISTINCT gm.source) FROM group_members gm
                 WHERE gm.group_id = ug.group_id AND gm.user_id = ug.user_id
                   AND gm.revoked_at IS NULL AND gm.valid_from <= CURRENT_TIMESTAMP
                   AND (gm.valid_until IS NULL OR gm.valid_until > CURRENT_TIMESTAMP)),
                ARRAY['derived']::TEXT[]
            ) AS "sources!",
            COALESCE(
                (SELECT ARRAY_AGG(DISTINCT gm.source_ad_group) FROM group_members gm
                 WHERE gm.group_id = ug.group_id AND gm.user_id = ug.user_id
                   AND gm.source_ad_group IS NOT NULL
                   AND gm.revoked_at IS NULL AND gm.valid_from <= CURRENT_TIMESTAMP
                   AND (gm.valid_until IS NULL OR gm.valid_until > CURRENT_TIMESTAMP)),
                ARRAY[]::TEXT[]
            ) AS "source_ad_groups!",
            (SELECT gm.valid_until FROM group_members gm
              WHERE gm.group_id = ug.group_id AND gm.user_id = ug.user_id
                AND gm.source = 'manual' AND gm.revoked_at IS NULL) AS "valid_until?"
        FROM user_groups_of($2) ug
        WHERE ug.group_id = $1
        "#,
            group_id.as_str(),
            &self.core.person_ids(None).await?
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

    pub async fn count_group_members(
        &self,
        group_id: &GroupId,
    ) -> Result<i64, crate::repositories::RepoError> {
        let count = sqlx::query_scalar!(
            r#"
        SELECT COUNT(DISTINCT ug.user_id)::BIGINT AS "count!"
        FROM user_groups_of($2) ug
        WHERE ug.group_id = $1
        "#,
            group_id.as_str(),
            &self.core.person_ids(None).await?
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(count)
    }

    // Why: reads `user_groups_of`, not the table, so a user with no rows
    // resolves to `unassigned` here exactly as they do in a listing. The
    // `group` authz dimension binds to this, so the two cannot disagree.
    pub async fn list_group_ids_for_user(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<GroupId>, crate::repositories::RepoError> {
        Ok(sqlx::query_scalar!(
            r#"SELECT group_id AS "group_id!: GroupId" FROM user_groups_of($2) WHERE user_id = $1 ORDER BY group_id"#,
            user_id.as_str(),
            &self.core.person_ids(Some(std::slice::from_ref(user_id))).await?
        )
        .fetch_all(&self.pool)
        .await?)
    }

    // Why: the AD groups that produced this user's directory memberships, read
    // off the membership rows they created. The bridge shows these on its account
    // card, so a person can see which directory group placed them.
    pub async fn list_source_ad_groups(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT DISTINCT source_ad_group AS "source_ad_group!" FROM group_members
           WHERE user_id = $1 AND source = 'adfs' AND source_ad_group IS NOT NULL
           ORDER BY 1"#,
            user_id.as_str()
        )
        .fetch_all(&self.pool)
        .await
    }

    // Why: a manual row the sweep already revoked is revived rather than refused —
    // the person was granted again, and the old window is what the audit trail
    // already recorded. A live manual row is the one conflict that means
    // "already a member".
    pub async fn insert_group_member(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
        granted_by: &UserId,
        valid_until: Option<DateTime<Utc>>,
    ) -> AdminResult<()> {
        let inserted = sqlx::query!(
            "INSERT INTO group_members (group_id, user_id, source, granted_by, valid_until)
         VALUES ($1, $2, 'manual', $3, $4)
         ON CONFLICT (group_id, user_id, source) DO UPDATE
            SET granted_by = EXCLUDED.granted_by,
                valid_from = CURRENT_TIMESTAMP,
                valid_until = EXCLUDED.valid_until,
                revoked_at = NULL
          WHERE group_members.revoked_at IS NOT NULL",
            group_id.as_str(),
            user_id.as_str(),
            granted_by.as_str(),
            valid_until
        )
        .execute(&self.pool)
        .await?;
        if inserted.rows_affected() == 0 {
            return Err(AdminError::Conflict(format!(
                "User {user_id} is already a manual member of {group_id}"
            )));
        }
        Ok(())
    }

    // Why: a directory-sourced membership cannot be removed here. It would
    // reappear at the member's next sign-in, so refusing says what is actually
    // true — the change belongs in AD.
    pub async fn delete_group_member(
        &self,
        group_id: &GroupId,
        user_id: &UserId,
    ) -> AdminResult<()> {
        let sources = sqlx::query_scalar!(
            r#"SELECT source AS "source!" FROM group_members
           WHERE group_id = $1 AND user_id = $2 AND revoked_at IS NULL"#,
            group_id.as_str(),
            user_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?;

        if sources.is_empty() {
            return Err(AdminError::NotFound(format!(
                "User {user_id} is not a member of {group_id}"
            )));
        }
        if !sources.iter().any(|s| s == "manual") {
            return Err(AdminError::Conflict(format!(
                "User {user_id} is in {group_id} through the directory; remove them from the AD group"
            )));
        }
        sqlx::query!(
            "DELETE FROM group_members WHERE group_id = $1 AND user_id = $2 AND source = 'manual'",
            group_id.as_str(),
            user_id.as_str()
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // Why: Replace this user's directory memberships with what the assertion's AD
    // groups map to.
    //
    // Why replace and not union: an AD group the user has left must stop
    // granting anything, and the assertion is the whole truth about their
    // current directory membership. Manual rows are untouched, which is the
    // point of keeping `source` in the key.
    pub async fn replace_directory_group_memberships(
        &self,
        user_id: &UserId,
        ad_groups: &[String],
    ) -> Result<(), crate::repositories::RepoError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!(
            "DELETE FROM group_members WHERE user_id = $1 AND source = 'adfs'",
            user_id.as_str()
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "INSERT INTO group_members (group_id, user_id, source, source_ad_group)
         SELECT m.group_id, $1, 'adfs', m.ad_group FROM group_ad_mappings m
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
