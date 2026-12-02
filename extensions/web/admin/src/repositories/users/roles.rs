//! The two halves of a user's role set, and the recomputation that joins
//! them.
//!
//! `users.roles` is the effective set every authorisation check reads, but it
//! has two independent writers: the directory projects roles from the AD
//! groups an assertion carried, and an admin grants roles by hand in the
//! dashboard. Only the manual half is stored — `user_manual_roles` — so the
//! directory half is whatever the effective set holds beyond it. That keeps
//! one row per manual grant and no second copy of what AD already says.
//!
//! A manual grant carries a validity window. The reads that decide what a
//! person holds see only rows inside it; the provenance read
//! (`directory_roles_on`) sees every row, expired included, because an expired
//! manual grant is still not something the directory said. The hourly sweep
//! deletes expired rows and rewrites `users.roles` from what is left
//! (`expire_manual_roles`).

use chrono::{DateTime, Utc};
use systemprompt::identifiers::UserId;

use crate::repositories::UsersRepository;
use crate::types::constants::ROLE_PLATFORM_ADMIN;

impl UsersRepository {
    pub async fn list_manual_roles(&self, user_id: &UserId) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query_scalar!(
            "SELECT role FROM user_manual_roles
         WHERE user_id = $1 AND valid_from <= CURRENT_TIMESTAMP
           AND (valid_until IS NULL OR valid_until > CURRENT_TIMESTAMP)
         ORDER BY role",
            user_id.as_str()
        )
        .fetch_all(&self.pool)
        .await
    }

    // Why: the earliest expiry across the manual grants, which is what the role
    // editor shows as "manual grants expire" — one window per save, so the rows
    // agree unless an older save set a different one.
    pub async fn find_manual_roles_valid_until(
        &self,
        user_id: &UserId,
    ) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
        sqlx::query_scalar!(
        r#"SELECT MIN(valid_until) AS "valid_until?" FROM user_manual_roles WHERE user_id = $1"#,
        user_id.as_str()
    )
    .fetch_one(&self.pool)
    .await
    }

    // Why: The roles the directory holds for this user: the effective set minus
    // what was granted by hand.
    //
    // Why derived rather than stored: the directory rewrites `users.roles` at
    // every sign-in from the assertion alone, so a stored copy would be a second
    // truth that can only go stale. A role held both ways counts as manual here,
    // which is the safe direction — revoking it is refused by no rule, and the
    // next sign-in restores it.
    pub async fn list_directory_roles(&self, user_id: &UserId) -> Result<Vec<String>, sqlx::Error> {
        directory_roles_on(&self.pool, user_id).await
    }

    pub async fn count_platform_admins(&self) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT COUNT(*)::BIGINT AS "count!" FROM users WHERE $1 = ANY(roles)"#,
            ROLE_PLATFORM_ADMIN
        )
        .fetch_one(&self.pool)
        .await
    }

    // Why: Replace this user's manual grants with `roles`.
    //
    // Why replace: the role editor sends the whole set it wants, so a diff here
    // would only be a second place for the two to disagree.
    //
    // Why the directory half is read first: it is derived as "effective minus
    // manual", so once the manual rows change the derivation would count a
    // revoked manual grant as directory-held and keep it. Snapshotting it before
    // the rewrite, inside the same transaction, is what makes a revoke stick.
    pub async fn set_manual_roles(
        &self,
        user_id: &UserId,
        roles: &[String],
        granted_by: &UserId,
        valid_until: Option<DateTime<Utc>>,
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let directory = directory_roles_on(&mut *tx, user_id).await?;
        sqlx::query!(
            "DELETE FROM user_manual_roles WHERE user_id = $1",
            user_id.as_str()
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "INSERT INTO user_manual_roles (user_id, role, granted_by, valid_until)
         SELECT $1, r, $3, $4 FROM UNNEST($2::TEXT[]) AS r ON CONFLICT DO NOTHING",
            user_id.as_str(),
            roles,
            granted_by.as_str(),
            valid_until
        )
        .execute(&mut *tx)
        .await?;
        write_effective_roles(&mut *tx, user_id, &directory).await?;
        tx.commit().await
    }

    // Why: Rewrite `users.roles` as the union of what the directory grants and what
    // was granted by hand, and return the result.
    //
    // `directory_roles` is `Some` at sign-in, where the assertion is the whole
    // truth about the directory half; `None` everywhere else, where the current
    // effective set already carries it and only the manual half has moved.
    pub async fn recompute_roles(
        &self,
        user_id: &UserId,
        directory_roles: Option<&[String]>,
    ) -> Result<Vec<String>, sqlx::Error> {
        let directory = match directory_roles {
            Some(roles) => roles.to_vec(),
            None => self.list_directory_roles(user_id).await?,
        };
        write_effective_roles(&self.pool, user_id, &directory).await
    }

    // Why: Delete this user's expired manual grants and rewrite the effective set
    // without them. The directory half is snapshotted before the delete for the
    // same reason `set_manual_roles` does it: derived as "effective minus manual",
    // it would otherwise absorb the expired role and keep it alive. Returns the
    // effective roles before and after so the caller can tell whether a manage
    // role was lost.
    pub async fn expire_manual_roles(
        &self,
        user_id: &UserId,
    ) -> Result<(Vec<String>, Vec<String>), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let before = sqlx::query_scalar!(
            r#"SELECT roles AS "roles!: Vec<String>" FROM users WHERE id = $1 FOR UPDATE"#,
            user_id.as_str()
        )
        .fetch_one(&mut *tx)
        .await?;
        let directory = directory_roles_on(&mut *tx, user_id).await?;
        sqlx::query!(
            "DELETE FROM user_manual_roles
         WHERE user_id = $1 AND valid_until IS NOT NULL AND valid_until <= CURRENT_TIMESTAMP",
            user_id.as_str()
        )
        .execute(&mut *tx)
        .await?;
        let after = write_effective_roles(&mut *tx, user_id, &directory).await?;
        tx.commit().await?;
        Ok((before, after))
    }

    // Why: the people the sweep has to visit — anyone holding a manual grant whose
    // window has closed.
    pub async fn list_users_with_expired_manual_roles(&self) -> Result<Vec<UserId>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT DISTINCT user_id AS "user_id!: UserId" FROM user_manual_roles
           WHERE valid_until IS NOT NULL AND valid_until <= CURRENT_TIMESTAMP
           ORDER BY user_id"#
        )
        .fetch_all(&self.pool)
        .await
    }

    // Why: the JWT bakes permissions in at issue time, so a write-tier role the
    // directory has taken away still rides in every token minted before this
    // sign-in; the caller tears those down when `lost_manage` is set.
    pub async fn project_directory_roles(
        &self,
        user_id: &UserId,
        directory_roles: &[String],
    ) -> Result<DirectoryProjection, sqlx::Error> {
        let mut before = self.list_directory_roles(user_id).await?;
        before.extend(self.list_manual_roles(user_id).await?);
        let roles = self.recompute_roles(user_id, Some(directory_roles)).await?;
        let manage =
            |held: &[String]| crate::types::role::has_any(held, crate::types::role::ROLES_MANAGE);
        Ok(DirectoryProjection {
            lost_manage: manage(&before) && !manage(&roles),
            roles,
        })
    }
}


async fn directory_roles_on<'e, E>(
    executor: E,
    user_id: &UserId,
) -> Result<Vec<String>, sqlx::Error>
where
    E: sqlx::PgExecutor<'e>,
{
    sqlx::query_scalar!(
        r#"
        SELECT r AS "r!" FROM users u, UNNEST(u.roles) AS r
        WHERE u.id = $1
          AND NOT EXISTS (
              SELECT 1 FROM user_manual_roles m
              WHERE m.user_id = u.id AND m.role = r)
        ORDER BY r
        "#,
        user_id.as_str()
    )
    .fetch_all(executor)
    .await
}


async fn write_effective_roles<'e, E>(
    executor: E,
    user_id: &UserId,
    directory: &[String],
) -> Result<Vec<String>, sqlx::Error>
where
    E: sqlx::PgExecutor<'e>,
{
    sqlx::query_scalar!(
        r#"
        UPDATE users SET roles = (
            SELECT COALESCE(ARRAY_AGG(DISTINCT r ORDER BY r), ARRAY[]::TEXT[])
            FROM (
                SELECT UNNEST($2::TEXT[]) AS r
                UNION
                SELECT role FROM user_manual_roles
                 WHERE user_id = $1 AND valid_from <= CURRENT_TIMESTAMP
                   AND (valid_until IS NULL OR valid_until > CURRENT_TIMESTAMP)
            ) all_roles
        )
        WHERE id = $1
        RETURNING roles AS "roles!"
        "#,
        user_id.as_str(),
        directory
    )
    .fetch_one(executor)
    .await
}


/// The effective roles after a sign-in, and whether it took a write-tier
/// role away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryProjection {
    pub roles: Vec<String>,
    pub lost_manage: bool,
}
