//! Read paths for user data, split by the page that consumes them.

mod detail;
mod events;
mod identity;
mod listing;
#[cfg(any(feature = "gateway", feature = "mcp"))]
mod member_activity;
mod role;
mod runtime;


pub use identity::IdentityEnvelope;

pub use role::UserAccessProfile;
pub use runtime::{UserRuntimeAggregate, UserRuntimeDetail};
