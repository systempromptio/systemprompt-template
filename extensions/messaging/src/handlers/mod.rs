//! The messaging route set under `/api/messaging`.
//!
//! Every route needs a signed-in user (`AuthzPolicy::user()`); the handlers
//! resolve the caller from the request context and pass it to the service,
//! which checks membership on every call.

mod conversations;
mod messages;
mod stream;

use std::sync::Arc;

use axum::http::Method;
use systemprompt::extension::RouteGroup;
use systemprompt::extension::prelude::*;
use systemprompt::extension::router::{
    ApiBase, BasePath, BodyLimit, RouteLimits, RouteSet, RouteSpec,
};
use systemprompt_messaging_wire::paths;

use crate::service::MessagingService;

pub(crate) const API_BASE: &str = paths::BASE;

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
    RouteSet::at::<MessagingState>(
        BasePath::Api(ApiBase::Extension(API_BASE)),
        RouteGroup::Extensions,
    )
    .route(Method::GET, paths::CONVERSATIONS, conversations::list, USER)
    .route(
        Method::POST,
        paths::CONVERSATIONS,
        conversations::create,
        USER,
    )
    .route(Method::GET, paths::CONVERSATION, conversations::show, USER)
    .route(
        Method::POST,
        paths::MEMBERS,
        conversations::add_member,
        USER,
    )
    .route(
        Method::DELETE,
        paths::MEMBER,
        conversations::remove_member,
        USER,
    )
    .route(Method::GET, paths::MESSAGES, messages::history, USER)
    .route(Method::POST, paths::MESSAGES, messages::post, USER)
    .route(Method::PATCH, paths::MESSAGE, messages::edit, USER)
    .route(Method::DELETE, paths::MESSAGE, messages::delete, USER)
    .route(Method::POST, paths::READ, messages::mark_read, USER)
    .route(Method::POST, paths::JOIN, conversations::join, USER)
    .route(
        Method::POST,
        paths::TURNS,
        conversations::refill_turns,
        USER,
    )
    .route(
        Method::GET,
        paths::DIRECTORY,
        conversations::directory,
        USER,
    )
    .route(Method::GET, paths::CHANNELS, conversations::channels, USER)
    .route(Method::GET, paths::UNREAD, conversations::unread, USER)
    .route(Method::GET, paths::STREAM, stream::stream, STREAM)
    .build()
}
