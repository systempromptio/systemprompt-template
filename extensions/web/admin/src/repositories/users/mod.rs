//! Persistence for users: identity, access, activity, devices, and usage.

pub mod access_control;
pub mod activity;
pub mod aggregates;
pub mod devices;
pub mod enrolment;
pub mod federated;
pub mod lookups;
pub mod mutations;
pub mod queries;
pub mod revocation;
pub mod roles;
pub mod roster;
pub mod sessions;
pub mod share_token;
#[cfg(feature = "gateway")]
pub mod usage;
pub mod user_settings;


pub mod connector_credentials;

pub mod connector_accounts;

impl crate::repositories::UsersRepository {
    // Why: the people a scoped page lists — every non-anonymous account inside
    // the caller's view, fingerprint-only accounts included in neither.
    pub(crate) async fn list_scoped_people(
        &self,
        scope: &crate::repositories::scope::SubjectScope,
    ) -> Result<Vec<systemprompt::users::User>, crate::repositories::RepoError> {
        let allowed = scope.as_sql();
        Ok(self
            .core
            .users
            .list_all()
            .await?
            .into_iter()
            .filter(|u| !u.email.ends_with("@anonymous.local"))
            .filter(|u| allowed.is_none_or(|ids| ids.iter().any(|id| id == u.id.as_str())))
            .collect())
    }

    pub async fn begin(&self) -> Result<sqlx::Transaction<'static, sqlx::Postgres>, sqlx::Error> {
        self.pool.begin().await
    }
}
