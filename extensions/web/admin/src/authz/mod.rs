//! Subject dimensions this extension adds to core's authorization resolver.
//!
//! Core resolves `user` and `role` and deliberately knows nothing else. Every
//! other dimension an operator wants to write rules against is a tenant
//! concept, declared here: a [`SubjectDimension`] describing where it sits in
//! the precedence ladder, and a [`SubjectAttributeProvider`][p] that looks up
//! the values a user holds for it.
//!
//! We declare four: [`project`], [`group`], [`connector`] and
//! [`organization`]. They form a ladder with core's — user (0), `project`
//! (140), `group` (150), `connector` (160), role (200), `organization` (300)
//! — where a lower number is the narrower, higher-priority scope. Groups
//! carry people and marketplace entitlement; projects are work attribution.
//! Both are DB rows an operator edits, and the directory's AD groups map into
//! them rather than being a dimension of their own. `connector` is the MCP
//! servers a person holds a ready connection to. A fifth provider, [`role`],
//! re-exposes core's own `role` dimension: the resolver ignores it, but the
//! gateway's quota resolver finds subjects only through this registry, so
//! without it a `subject: role` window has nothing to key on. The same goes
//! for `organization`, which is why it exists as a dimension at all.
//! Adding another — cost centre, clearance, jurisdiction — means writing a
//! provider beside them and one
//! `register_subject_attribute_provider!` call; no core change, and no edit to
//! the resolve call sites, because they all read the deployment's subject
//! attribute source that core builds from every registration.
//!
//! [p]: systemprompt_governance::authz::SubjectAttributeProvider

mod account;
pub use account::{AccountStanding, account_scope, account_standing};
pub(crate) mod catalog;
pub mod connector;
pub mod group;
pub mod organization;
pub mod primary;
pub mod project;
pub mod role;

use std::sync::Arc;

use systemprompt_governance::authz::SharedSubjectAttributeProvider;

use crate::authz::connector::ConnectorAttributeProvider;
use crate::authz::group::GroupAttributeProvider;
use crate::authz::organization::OrganizationAttributeProvider;
use crate::authz::project::ProjectAttributeProvider;
use crate::authz::role::RoleAttributeProvider;

systemprompt_governance::register_subject_attribute_provider!(|ctx| {
    let provider: SharedSubjectAttributeProvider =
        Arc::new(GroupAttributeProvider::new(Arc::clone(&ctx.pool)));
    provider
});

systemprompt_governance::register_subject_attribute_provider!(|ctx| {
    let provider: SharedSubjectAttributeProvider =
        Arc::new(ProjectAttributeProvider::new(Arc::clone(&ctx.pool)));
    provider
});

systemprompt_governance::register_subject_attribute_provider!(|ctx| {
    let provider: SharedSubjectAttributeProvider = Arc::new(ConnectorAttributeProvider::new(
        Arc::clone(&ctx.pool),
        ctx.services.clone(),
    ));
    provider
});

systemprompt_governance::register_subject_attribute_provider!(|_ctx| {
    let provider: SharedSubjectAttributeProvider = Arc::new(OrganizationAttributeProvider);
    provider
});

systemprompt_governance::register_subject_attribute_provider!(|ctx| {
    let provider: SharedSubjectAttributeProvider =
        Arc::new(RoleAttributeProvider::new(Arc::clone(&ctx.pool)));
    provider
});

// Why: core's closed provenance vocabulary stamps a console write with the
// account that made it, which is also what ingestion refuses to overwrite.
#[must_use]
pub fn console_source(actor: &systemprompt::identifiers::UserId) -> String {
    format!(
        "{}{}",
        systemprompt_governance::authz::CONSOLE_SOURCE_PREFIX,
        actor.as_str()
    )
}
