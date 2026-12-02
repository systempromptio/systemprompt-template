//! Export routes: one surface for every table the console renders — the
//! file in any format and column selection, and the preview the dialog
//! counts from (`export::registry` says which tables exist) — and the
//! document shape, one conversation with every message body, tool call,
//! decision, finding and hook event, alone or as JSON Lines for a set.

use std::sync::Arc;

use axum::Router;
use axum::routing::get;

use crate::export;
use crate::repositories::AdminRepositories;

pub(super) fn routes() -> Router<Arc<AdminRepositories>> {
    let routes = Router::new()
        .route("/export/{dataset}", get(export::handler::export_file))
        .route(
            "/export/{dataset}/preview",
            get(export::handler::export_preview),
        );
    #[cfg(feature = "agents")]
    let routes = routes.merge(transcript_routes());
    routes
}

#[cfg(feature = "agents")]
fn transcript_routes() -> Router<Arc<AdminRepositories>> {
    Router::new()
        // Why: static segments win over `{dataset}`, so the transcript
        // routes sit beside the table route; no dataset may be named
        // `transcripts`. (They were `/export/conversation(s)`, which shadowed
        // the `conversations` table and served JSON Lines in its place.)
        .route(
            "/export/transcripts",
            get(export::document::handler::export_conversations),
        )
        .route(
            "/export/transcripts/preview",
            get(export::document::handler::export_conversations_preview),
        )
        .route(
            "/export/transcripts/{context_id}",
            get(export::document::handler::export_conversation),
        )
}
