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
//! (`list_directory_roles`) sees every row, expired included, because an
//! expired manual grant is still not something the directory said. The hourly
//! sweep deletes expired rows and rewrites `users.roles` from what is left
//! (`expire_manual_roles`).

use chrono::{DateTime, Utc};
use systemprompt::identifiers::UserId;

use crate::repositories::{RepoError, UsersRepository};
use crate::types::constants::ROLE_PLATFORM_ADMIN;

const ROLE_CHANGE_LOCK: i64 = 0x726f_6c65_5f63_6867;

impl UsersRepository {
    pub async fn list_manual_roles(&self, user_id: &UserId) -> Result<Vec<String>, RepoError> {
        Ok(sqlx::query_scalar!(
            "SELECT role FROM user_manual_roles
         WHERE user_id = $1 AND valid_from <= CURRENT_TIMESTAMP
           AND (valid_until IS NULL OR valid_until > CURRENT_TIMESTAMP)
         ORDER BY role",
            user_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?)
    }

    // Why: the earliest expiry across the manual grants, which is what the role
    // editor shows as "manual grants expire" — one window per save, so the rows
    // agree unless an older save set a different one.
    pub async fn find_manual_roles_valid_until(
        &self,
        user_id: &UserId,
    ) -> Result<Option<DateTime<Utc>>, RepoError> {
        Ok(sqlx::query_scalar!(
            r#"SELECT MIN(valid_until) AS "valid_until?" FROM user_manual_roles WHERE user_id = $1"#,
            user_id.as_str()
        )
        .fetch_one(&self.pool)
        .await?)
    }

    // Why: The roles the directory holds for this user: the effective set minus
    // what was granted by hand.
    //
    // Why derived rather than stored: the directory rewrites `users.roles` at
    // every sign-in from the assertion alone, so a stored copy would be a second
    // truth that can only go stale. A role held both ways counts as manual here,
    // which is the safe direction — revoking it is refused by no rule, and the
    // next sign-in restores it.
    pub async fn list_directory_roles(&self, user_id: &UserId) -> Result<Vec<String>, RepoError> {
        let held = self
            .core
            .users
            .find_by_id(user_id)
            .await?
            .map(|u| u.roles)
            .unwrap_or_default();
        let manual = sqlx::query_scalar!(
            "SELECT role FROM user_manual_roles WHERE user_id = $1",
            user_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?;
        let mut directory: Vec<String> = held.into_iter().filter(|r| !manual.contains(r)).collect();
        directory.sort();
        directory.dedup();
        Ok(directory)
    }

    // Why: the last-admin rule reads a count and then writes, so two
    // demotions of the last two admins would each see two and both land.
    // Every role change holds this lock from the count until its write is
    // done; dropping the guard without `release` rolls back and frees it.
    pub async fn lock_role_changes(&self) -> Result<RoleChangeLock, RepoError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query_scalar!(
            r#"SELECT 1 AS "locked!" FROM (SELECT pg_advisory_xact_lock($1)) AS held"#,
            ROLE_CHANGE_LOCK
        )
        .fetch_one(&mut *tx)
        .await?;
        Ok(RoleChangeLock { tx })
    }

    pub async fn count_active_platform_admins(&self) -> Result<i64, RepoError> {
        let admins = self
            .core
            .users
            .list_active_ids_with_role(ROLE_PLATFORM_ADMIN, i64::MAX)
            .await?;
        Ok(i64::try_from(admins.len()).unwrap_or(i64::MAX))
    }

    // Why: Replace this user's manual grants with `roles`.
    //
    // Why replace: the role editor sends the whole set it wants, so a diff here
    // would only be a second place for the two to disagree.
    //
    // Why the directory half is read first: it is derived as "effective minus
    // manual", so once the manual rows change the derivation would count a
    // revoked manual grant as directory-held and keep it.
    pub async fn set_manual_roles(
        &self,
        user_id: &UserId,
        roles: &[String],
        granted_by: &UserId,
        valid_until: Option<DateTime<Utc>>,
    ) -> Result<(), RepoError> {
        let directory = self.list_directory_roles(user_id).await?;
        let mut tx = self.pool.begin().await?;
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
        tx.commit().await?;
        self.write_effective_roles(user_id, &directory).await?;
        Ok(())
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
    ) -> Result<Vec<String>, RepoError> {
        let directory = match directory_roles {
            Some(roles) => roles.to_vec(),
            None => self.list_directory_roles(user_id).await?,
        };
        self.write_effective_roles(user_id, &directory).await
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
    ) -> Result<(Vec<String>, Vec<String>), RepoError> {
        let before = self
            .core
            .users
            .find_by_id(user_id)
            .await?
            .map(|u| u.roles)
            .unwrap_or_default();
        let directory = self.list_directory_roles(user_id).await?;
        sqlx::query!(
            "DELETE FROM user_manual_roles
         WHERE user_id = $1 AND valid_until IS NOT NULL AND valid_until <= CURRENT_TIMESTAMP",
            user_id.as_str()
        )
        .execute(&self.pool)
        .await?;
        let after = self.write_effective_roles(user_id, &directory).await?;
        Ok((before, after))
    }

    async fn write_effective_roles(
        &self,
        user_id: &UserId,
        directory: &[String],
    ) -> Result<Vec<String>, RepoError> {
        let mut roles = self.list_manual_roles(user_id).await?;
        roles.extend_from_slice(directory);
        roles.sort();
        roles.dedup();
        Ok(self.core.users.assign_roles(user_id, &roles).await?.roles)
    }

    // Why: the people the sweep has to visit — anyone holding a manual grant whose
    // window has closed.
    pub async fn list_users_with_expired_manual_roles(&self) -> Result<Vec<UserId>, RepoError> {
        Ok(sqlx::query_scalar!(
            r#"SELECT DISTINCT user_id AS "user_id!: UserId" FROM user_manual_roles
           WHERE valid_until IS NOT NULL AND valid_until <= CURRENT_TIMESTAMP
           ORDER BY user_id"#
        )
        .fetch_all(&self.pool)
        .await?)
    }

    // Why: the JWT bakes permissions in at issue time, so a write-tier role the
    // directory has taken away still rides in every token minted before this
    // sign-in; the caller tears those down when `lost_manage` is set.
    pub async fn project_directory_roles(
        &self,
        user_id: &UserId,
        directory_roles: &[String],
    ) -> Result<DirectoryProjection, RepoError> {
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


/// The role-change lock, held until [`RoleChangeLock::release`] or drop.
#[derive(Debug)]
pub struct RoleChangeLock {
    tx: sqlx::Transaction<'static, sqlx::Postgres>,
}

impl RoleChangeLock {
    pub async fn release(self) -> Result<(), RepoError> {
        self.tx.commit().await?;
        Ok(())
    }
}

/// The effective roles after a sign-in, and whether it took a write-tier
/// role away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryProjection {
    pub roles: Vec<String>,
    pub lost_manage: bool,
}
