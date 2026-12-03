//! The messaging route set under `/api/messaging`.
//!
//! Every route needs a signed-in user (`AuthzPolicy::user()`); the handlers
//! resolve the caller from the request context and pass it to the service,
//! which checks membership on every call.

mod conversations;
mod messages;
mod people;
mod stream;

use std::sync::Arc;

use axum::http::Method;
use systemprompt::extension::RouteGroup;
use systemprompt::extension::prelude::*;
use systemprompt::extension::router::{ApiBase, BasePath, BodyLimit, RouteLimits, RouteSet, RouteSpec};

use crate::service::MessagingService;

pub(crate) const API_BASE: &str = "/api/messaging";

const LIMITS: RouteLimits = RouteLimits {
    rate: RateLimit::new("messaging", RateBudget::Contexts),
    body: BodyLimit::Default,
};
const STREAM_LIMITS: RouteLimits = RouteLimits {
    rate: RateLimit::new("messaging_stream", RateBudget::Stream),
    body: BodyLimit::Default,
};
const USER: RouteSpec = RouteSpec::new(AuthzPolicy::user(), ContextKind::User, LIMITS);
const STREAM: RouteSpec = RouteSpec::new(AuthzPolicy::user(), ContextKind::User, STREAM_LIMITS);

#[derive(Debug, Clone)]
pub(crate) struct MessagingState(Arc<MessagingService>);

impl MessagingState {
    pub(crate) fn service(&self) -> &MessagingService {
        &self.0
    }
}

impl FromState for MessagingState {
    fn from_state(r: &Resolved<'_>) -> Result<Self, MissingDependency> {
        Ok(Self(r.get::<Arc<MessagingService>>()?))
    }
}

pub(crate) fn route_set() -> RouteSet {
    RouteSet::at::<MessagingState>(BasePath::Api(ApiBase::Extension(API_BASE)), RouteGroup::Extensions)
        .route(Method::GET, "/conversations", conversations::list, USER)
        .route(Method::POST, "/conversations", conversations::create, USER)
        .route(Method::GET, "/conversations/{id}", conversations::show, USER)
        .route(
            Method::POST,
            "/conversations/{id}/members",
            conversations::add_member,
            USER,
        )
        .route(
            Method::DELETE,
            "/conversations/{id}/members/{user_id}",
            conversations::remove_member,
            USER,
        )
        .route(Method::GET, "/conversations/{id}/messages", messages::history, USER)
        .route(Method::POST, "/conversations/{id}/messages", messages::post, USER)
        .route(
            Method::PATCH,
            "/conversations/{id}/messages/{message_id}",
            messages::edit,
            USER,
        )
        .route(
            Method::DELETE,
            "/conversations/{id}/messages/{message_id}",
            messages::delete,
            USER,
        )
        .route(Method::POST, "/conversations/{id}/read", messages::mark_read, USER)
        .route(Method::GET, "/unread", conversations::unread, USER)
        .route(Method::GET, "/people", people::list, USER)
        .route(Method::GET, "/stream", stream::stream, STREAM)
        .build()
}
