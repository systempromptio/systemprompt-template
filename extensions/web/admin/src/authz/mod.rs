//! Subject dimensions this extension adds to core's authorization resolver.
//!
//! Core resolves `user` and `role` and deliberately knows nothing else. Every
//! other dimension an operator wants to write rules against is a tenant
//! concept, declared here: a [`SubjectDimension`] describing where it sits in
//! the precedence ladder, and a [`SubjectAttributeProvider`] that looks up
//! the values a user holds for it.
//!
//! We declare four: [`project`], [`group`], [`connector`] and
//! [`organization`]. They form a ladder with core's — user (0), `project`
//! (140), `group` (150), `connector` (160), role (200), `organization` (300)
//! — where a lower number is the narrower, higher-priority scope. Groups
//! carry people and marketplace entitlement; projects are work attribution.
//! Both are DB rows an operator edits, and the directory's AD groups map into
//! them rather than being a dimension of their own. `connector` is the MCP
//! servers a person holds a ready connection to. Core's `users` member
//! provides the `role` dimension itself (a reserved dimension no member may
//! declare), so the gateway's quota resolver finds a `subject: role` window
//! through core's provider.
//! Adding another — cost centre, clearance, jurisdiction — means writing a
//! provider beside them and one `subject_attributes` line in
//! [`contribute_subject_attributes`]; no core change, and no edit to
//! the resolve call sites, because they all read the registry through
//! [`subject_attributes_for`] and [`dimensions`].

use crate::repositories::AdminRepositories;
mod account;
pub use account::{AccountStanding, account_scope, account_standing};
pub(crate) mod catalog;
pub mod connector;
pub mod group;
pub mod organization;
pub mod primary;
pub mod project;

use std::sync::Arc;

use systemprompt::database::DbPool;
use systemprompt::extension::{Contributions, FactoryError, Resolved};
use systemprompt::governance::authz::{
    AuthzError, SubjectAttributeSource, SubjectAttributes, SubjectDimension, SubjectSourceCell,
    SubjectSourceError,
};
use systemprompt::identifiers::UserId;
use systemprompt::traits::authz::SubjectAttributeProvider;

use crate::authz::connector::ConnectorAttributeProvider;
use crate::authz::group::GroupAttributeProvider;
use crate::authz::organization::OrganizationAttributeProvider;
use crate::authz::project::ProjectAttributeProvider;

pub fn contribute_subject_attributes(c: &mut Contributions<'_>) {
    c.subject_attributes(|r: &Resolved<'_>| {
        let provider: Arc<dyn SubjectAttributeProvider> =
            Arc::new(GroupAttributeProvider::new(repositories(r)?));
        Ok(provider)
    })
    .subject_attributes(|r: &Resolved<'_>| {
        let provider: Arc<dyn SubjectAttributeProvider> =
            Arc::new(ProjectAttributeProvider::new(repositories(r)?));
        Ok(provider)
    })
    .subject_attributes(|r: &Resolved<'_>| {
        let provider: Arc<dyn SubjectAttributeProvider> =
            Arc::new(ConnectorAttributeProvider::new(
                repositories(r)?,
                r.get::<systemprompt::manifest::services::InstallServicesView>()?,
            ));
        Ok(provider)
    })
    .subject_attributes(|_r: &Resolved<'_>| {
        let provider: Arc<dyn SubjectAttributeProvider> = Arc::new(OrganizationAttributeProvider);
        Ok(provider)
    });
}

// Why: the source the console stamps on a rule it writes; core keeps any
// `console:`-prefixed row through a services reconcile.
pub const CONSOLE_SOURCE: &str = "console:admin";

fn repositories(r: &Resolved<'_>) -> Result<Arc<AdminRepositories>, FactoryError> {
    Ok(Arc::new(AdminRepositories::new(&r.get::<DbPool>()?.pool())))
}

/// Why the registered subject dimensions or a subject's values could not be
/// read.
#[derive(Debug, thiserror::Error)]
pub enum SubjectError {
    #[error("the subject source is not bound")]
    Source(#[from] SubjectSourceError),
    #[error("the subject's attributes could not be gathered")]
    Gather(#[from] AuthzError),
}

impl From<SubjectError> for crate::error::AdminError {
    fn from(value: SubjectError) -> Self {
        Self::internal(value)
    }
}

pub fn dimensions(subjects: &SubjectSourceCell) -> Result<Vec<SubjectDimension>, SubjectError> {
    Ok(subjects.get()?.dimensions().to_vec())
}

// Why: The subject's values for every registered dimension. The one async step
// in the authorization path; call it once per request and reuse the result
// across entities.
pub async fn subject_attributes_for(
    subjects: &SubjectSourceCell,
    user_id: &UserId,
) -> Result<SubjectAttributes, SubjectError> {
    Ok(subjects.get()?.gather(user_id).await?)
}
