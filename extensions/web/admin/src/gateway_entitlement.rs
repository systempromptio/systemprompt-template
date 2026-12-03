//! Gateway guard enforcing which routes a caller is entitled to.
//!
//! Registered through `register_gateway_guard!` and consulted by the gateway
//! on every `/v1/messages` request right after the quota precheck. The
//! resolved route is a `gateway_route` entity, so this is the ordinary authz
//! resolver run over the same rules the access matrix shows, with every
//! subject dimension in the ladder. A denial is 403: no amount of retrying
//! buys a model the caller is not entitled to.

use std::sync::Arc;

use sqlx::PgPool;
use systemprompt::extension::{
    ExtensionContext, GatewayDenyReason, GatewayGuardRequest, GatewayRequestGuard,
    register_gateway_guard,
};
use systemprompt::identifiers::{RouteId, UserId};
use systemprompt::models::authz::{SubjectAttributeSource, SubjectSourceError};
use systemprompt::traits::DatabaseHandle;
use systemprompt_governance::authz::resolver::{ResolveInput, resolve};
use systemprompt_governance::authz::{Decision, EntityRef};

use crate::repositories::config::gateway_acl;

#[derive(Clone)]
pub struct RouteEntitlementGuard {
    subjects: Arc<dyn SubjectAttributeSource>,
}

impl std::fmt::Debug for RouteEntitlementGuard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RouteEntitlementGuard")
            .finish_non_exhaustive()
    }
}

impl RouteEntitlementGuard {
    #[must_use]
    pub fn new(subjects: Arc<dyn SubjectAttributeSource>) -> Self {
        Self { subjects }
    }
}

#[derive(Debug, thiserror::Error)]
enum RouteResolutionError {
    #[error("route authorization lookup failed: {0}")]
    Database(#[from] sqlx::Error),
    #[error("subject attributes unavailable: {0}")]
    Subjects(#[from] SubjectSourceError),
}

#[async_trait::async_trait]
impl GatewayRequestGuard for RouteEntitlementGuard {
    async fn check(
        &self,
        db: &dyn DatabaseHandle,
        request: &GatewayGuardRequest<'_>,
    ) -> Result<(), GatewayDenyReason> {
        let Some(route_id) = request.route_id else {
            return Ok(());
        };
        let Some(database) = db
            .as_any()
            .downcast_ref::<systemprompt::database::Database>()
        else {
            return Err(GatewayDenyReason::unavailable(
                "Authorization database unavailable",
            ));
        };
        let pool = database.pool();
        let user_id = UserId::new(request.user_id.to_owned());
        let route_id = RouteId::new(route_id);
        let decision = resolve_route(self.subjects.as_ref(), pool.as_ref(), &route_id, &user_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %user_id, %route_id, "authorization_unavailable");
                GatewayDenyReason::unavailable("Authorization temporarily unavailable")
            })?;
        if decision.permits() {
            return Ok(());
        }

        tracing::warn!(
            user_id = %request.user_id,
            route_id = %route_id,
            model = %request.model,
            ?decision,
            "gateway request denied: route not granted to the caller",
        );
        Err(GatewayDenyReason::forbidden(format!(
            "{} is not available to your account.",
            request.model
        )))
    }
}

async fn resolve_route(
    subjects: &dyn SubjectAttributeSource,
    pool: &PgPool,
    route_id: &RouteId,
    user_id: &UserId,
) -> Result<Decision, RouteResolutionError> {
    let entity = gateway_acl::find_entity(pool, route_id)
        .await
        .inspect_err(|e| tracing::warn!(error = %e, %route_id, "route entity lookup failed"))?;
    let rules = gateway_acl::list_rules_for_route(pool, route_id)
        .await
        .inspect_err(|e| tracing::warn!(error = %e, %route_id, "route rule lookup failed"))?;
    let user_roles = load_roles(pool, user_id).await?;
    let attributes = subjects.resolve_all(user_id).await?;

    let entity_ref = EntityRef::GatewayRoute(route_id.clone());

    Ok(resolve(ResolveInput {
        entity: &entity_ref,
        rules: &rules,
        user_id,
        user_roles: &user_roles,
        default_included: entity.map(|e| e.default_included),
        parents: &[],
        attributes: &attributes,
        dimensions: subjects.dimensions(),
    }))
}

async fn load_roles(pool: &PgPool, user_id: &UserId) -> Result<Vec<String>, sqlx::Error> {
    let identity = crate::repositories::users::queries::find_identity_envelope(pool, user_id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
    if identity.status != "active" {
        return Err(sqlx::Error::RowNotFound);
    }
    Ok(identity.roles)
}

register_gateway_guard!(
    factory = |ctx: &dyn ExtensionContext| {
        Arc::new(RouteEntitlementGuard::new(ctx.subject_attributes()))
    }
);
