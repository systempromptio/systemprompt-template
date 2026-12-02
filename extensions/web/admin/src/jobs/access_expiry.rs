//! `access_expiry` job: the hourly sweep that makes a validity window bind
//! everywhere the read path cannot.
//!
//! Group and project membership hide an expired row the moment its window
//! passes; the sweep stamps `revoked_at` so the row is durable evidence and
//! recomputes the person's primary scope. Manual roles, access rules and
//! device certificates are read by core — `users.roles`, the resolver, the
//! device gate — so for those the sweep is the enforcement: it rewrites the
//! effective role set, deletes the rule row, stamps the certificate revoked.
//! A person whose expiry took away a manage role loses their live
//! credentials too, exactly as a demotion in the role editor does.

use crate::types::{ROLES_MANAGE, has_any};
use sqlx::PgPool;
use systemprompt::database::DbPool;
use systemprompt::identifiers::UserId;
use systemprompt::traits::{Job, JobContext, JobResult};

use crate::jobs::error::JobError;

#[derive(Debug, Clone, Copy, Default)]
pub struct AccessExpiryJob;

/// What one sweep did, for the log line and the job stats.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ExpirySweep {
    pub memberships: u64,
    pub roles_users: u64,
    pub access_revoked: u64,
    pub rules: u64,
    pub device_certs: u64,
}

impl ExpirySweep {
    #[must_use]
    pub const fn total(self) -> u64 {
        self.memberships + self.roles_users + self.rules + self.device_certs
    }
}

// Why: whether losing these roles took a manage role away — the same test the
// role editor applies before it revokes live credentials.
#[must_use]
pub fn lost_manage_role(before: &[String], after: &[String]) -> bool {
    has_any(before, ROLES_MANAGE) && !has_any(after, ROLES_MANAGE)
}

impl AccessExpiryJob {
    pub async fn execute_with_pool(pool: &PgPool) -> Result<JobResult, JobError> {
        let start = std::time::Instant::now();
        let sweep = Self::sweep(&crate::repositories::AdminRepositories::new(pool)).await?;
        let duration_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        tracing::info!(
            memberships = sweep.memberships,
            roles_users = sweep.roles_users,
            access_revoked = sweep.access_revoked,
            rules = sweep.rules,
            device_certs = sweep.device_certs,
            duration_ms,
            "Access expiry sweep complete"
        );
        Ok(JobResult::success()
            .with_stats(sweep.total(), 0)
            .with_duration(duration_ms))
    }

    async fn sweep(
        repos: &crate::repositories::AdminRepositories,
    ) -> Result<ExpirySweep, JobError> {
        let mut sweep = ExpirySweep::default();

        let expired = repos.scope.revoke_expired_memberships().await?;
        sweep.memberships = expired.group_rows + expired.project_rows;
        for user in &expired.users {
            repos.scope.recompute_scope_defaults_for_user(user).await?;
        }

        for user in repos.users.list_users_with_expired_manual_roles().await? {
            let (before, after) = repos.users.expire_manual_roles(&user).await?;
            sweep.roles_users += 1;
            if lost_manage_role(&before, &after) {
                Self::revoke(repos, &user).await?;
                sweep.access_revoked += 1;
            }
        }

        sweep.rules = repos.access_control.delete_expired_rules().await?;
        sweep.device_certs = repos.devices.revoke_expired_device_certs().await?;
        Ok(sweep)
    }

    async fn revoke(
        repos: &crate::repositories::AdminRepositories,
        user: &UserId,
    ) -> Result<(), JobError> {
        let counts = repos.users.revoke_user_access(user).await?;
        tracing::warn!(
            user = %user,
            sessions = counts.sessions,
            api_keys = counts.api_keys,
            device_certs = counts.device_certs,
            "Manage role expired; live credentials revoked"
        );
        Ok(())
    }
}

#[async_trait::async_trait]
impl Job for AccessExpiryJob {
    fn name(&self) -> &'static str {
        "access_expiry"
    }

    fn tags(&self) -> Vec<&'static str> {
        vec![systemprompt_web_shared::JOB_TAG]
    }

    fn description(&self) -> &'static str {
        "Revokes expired memberships, manual roles, access rules and device certificates"
    }

    fn schedule(&self) -> &'static str {
        "0 5 * * * *"
    }

    async fn execute(
        &self,
        ctx: &JobContext,
    ) -> Result<JobResult, systemprompt::traits::ProviderError> {
        let db = ctx.get::<DbPool>()?;
        let pool = db.write_pool();

        Ok(Self::execute_with_pool(&pool).await?)
    }
}
