//! A page that publishes itself, and Refresh data (dynapps `bridge.js`
//! `publish`, dynwork `live.tsx` `refresh`): a publish goes to the instance
//! against the version the viewer loaded and, landed or lost to a newer one,
//! loads the page again; Refresh data loads the page again from the Drive, so
//! its calls run their tools again. The instance has no route that drops what
//! it caches for a page (dynwork's `invalidate`), so a read the page asks to
//! serve from the cache may still be served from it.

use systemprompt_identifiers::{DocumentId, DocumentRevisionId};
// JSON: the runtime contract's results are schema-less values.
use serde_json::{Map, Value};

use super::super::super::super::LiveApp;
use super::flow::{ask, desk};
use super::runtime::{answer, refuse};
use super::{LiveCall, LiveProblem};

pub(crate) fn refresh(app: &mut LiveApp) {
    let d = desk(app);
    let Some(document) = d.document.clone() else {
        return;
    };
    d.reload = true;
    d.loaded = false;
    d.marked_with = None;
    d.source = None;
    ask(app, LiveCall::Source(document));
}

pub(super) fn publish(app: &mut LiveApp, id: u64, html: String) {
    let d = desk(app);
    let document = d.document.clone();
    let p = d.permissions.as_ref();
    let allowed = p
        .and_then(|p| p.capabilities.as_ref())
        .is_some_and(|c| c.publishes());
    let base = p.and_then(|p| p.revision.clone());
    let said = match (document, base) {
        (Some(document), Some(base)) if allowed => {
            let call = LiveCall::Publish {
                document,
                id,
                html,
                base,
            };
            return ask(app, call);
        },
        _ if !allowed => refuse(
            id,
            "not_granted",
            "this page does not declare publishing itself",
        ),
        _ => refuse(id, "unavailable", "the page's version is not known yet"),
    };
    d.outbox.push(said);
}

pub(super) fn published(
    app: &mut LiveApp,
    document: &DocumentId,
    id: u64,
    result: Result<String, LiveProblem>,
) {
    let d = desk(app);
    if d.document.as_ref() != Some(document) {
        return;
    }
    let said = match result {
        Ok(version) => {
            if let Some(p) = d.permissions.as_mut() {
                p.revision = Some(DocumentRevisionId::new(version.clone()));
            }
            let mut out = Map::new();
            out.insert("version".to_owned(), Value::from(version));
            answer(id, Value::Object(out))
        },
        Err(LiveProblem::Conflict) => refuse(id, "conflict", "a newer version of the page is live"),
        Err(_) => refuse(id, "upstream_error", "the page was not published"),
    };
    d.outbox.push(said);
    refresh(app);
}
