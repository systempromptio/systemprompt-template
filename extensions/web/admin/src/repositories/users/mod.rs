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
    pub async fn begin(&self) -> Result<sqlx::Transaction<'static, sqlx::Postgres>, sqlx::Error> {
        self.pool.begin().await
    }
}
