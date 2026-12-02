//! The "Who gets this" panel as the catalog detail pages build it: the
//! entity's own page URL, so the "Why?" form and every access link stay on
//! the page the reader is already looking at.

use crate::env::AdminEnv;
use crate::error::AdminResult;


use super::view;
use crate::handlers::ssr::entity_panel::{EntityAccessView, PanelRequest, build_entity_panel};
use crate::repositories::AdminRepositories;
use crate::types::{ENTITY_PLUGIN, ENTITY_SKILL, UserContext};

pub(crate) async fn panel(
    env: &AdminEnv,
    repos: &AdminRepositories,
    user_ctx: &UserContext,
    entity: (&str, &str),
    why: Option<&str>,
) -> AdminResult<EntityAccessView> {
    let page_url = match entity.0 {
        ENTITY_PLUGIN => view::plugin_url(entity.1),
        ENTITY_SKILL => view::skill_url(entity.1),
        _ => view::mcp_url(entity.1),
    };
    build_entity_panel(
        env,
        repos,
        PanelRequest {
            entity_type: entity.0,
            entity_id: entity.1,
            page_url: &page_url,
            why,
            can_write: user_ctx.is_admin,
            note: None,
        },
    )
    .await
}
