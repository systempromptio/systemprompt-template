//! The planes this instance syncs, in page order.
//!
//! One line per plane; the page renders one card per entry here, so adding
//! a plane is an `impl` and a line. `access_control` first because it is
//! the entitlement, `groups` next because the rules name its ids, and
//! `gateway_policies` after it because the console also edits it in place,
//! then the two planes whose runtime input is a file core reads at boot:
//! `gateway_routes` and `governance`.

use super::access_control::AccessControlPlane;
use super::gateway_policies::GatewayPoliciesPlane;
use super::gateway_routes::GatewayRoutesPlane;
use super::governance::GovernancePlane;
use super::groups::GroupsPlane;
use super::plane::SyncPlane;
use systemprompt_web_shared::HostContext;

#[must_use]
pub fn planes(host: &HostContext) -> Vec<Box<dyn SyncPlane>> {
    vec![
        Box::new(AccessControlPlane::new(host.clone())),
        Box::new(GroupsPlane::new(host.clone())),
        Box::new(GatewayPoliciesPlane::new(host.clone())),
        Box::new(GatewayRoutesPlane::new(host.clone())),
        Box::new(GovernancePlane::new(host.clone())),
    ]
}

#[must_use]
pub fn find_plane(host: &HostContext, id: &str) -> Option<Box<dyn SyncPlane>> {
    planes(host).into_iter().find(|p| p.id() == id)
}
