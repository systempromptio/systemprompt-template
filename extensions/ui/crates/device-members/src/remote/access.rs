//! What a paired phone may open on this desktop, and nothing else.
//!
//! A phone reaches three routes: one request (`POST /v1/remote`), the event
//! stream (`GET /v1/events`) and a page of one session's transcript
//! (`GET /v1/sessions/<id>/messages`, with `before` and `limit`). Every other
//! stream is refused with 403 before anything runs: no terminal, shell, file
//! write, credential, configuration, MCP or extension management, no
//! WebSocket, and nothing of the desktop's accounts or remote control itself.
//! A path holds plain characters only, so nothing percent-encoded and no `.`
//! segment reads as another route.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::engine::store::{MessageId, SessionId};
use systemprompt::remote_protocol::mux::OpenRequest;

use super::wire::{ASK_PATH, EVENTS_PATH, PAGE_PREFIX, PAGE_SUFFIX};

pub const FORBIDDEN: u16 = 403;
pub const PAGE_LIMIT: usize = 50;
const MAX_PAGE_LIMIT: usize = 200;
const MAX_TARGET: usize = 512;

/// A stream a phone may open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamRoute {
    Ask,
    Events,
    Page {
        session_id: SessionId,
        before: Option<MessageId>,
        limit: usize,
    },
}

fn plain(path: &str) -> bool {
    path.starts_with('/')
        && path[1..].split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment != ".."
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
        })
}

fn query_pairs(query: &str) -> Option<Vec<(&str, &str)>> {
    if query.is_empty() {
        return Some(Vec::new());
    }
    query
        .split('&')
        .map(|pair| {
            let (key, value) = pair.split_once('=')?;
            value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
                .then_some((key, value))
        })
        .collect()
}

fn page(path: &str, query: &str) -> Option<StreamRoute> {
    let id = path.strip_prefix(PAGE_PREFIX)?.strip_suffix(PAGE_SUFFIX)?;
    let session_id = SessionId::parse(id).ok()?;
    let mut before = None;
    let mut limit = PAGE_LIMIT;
    for (key, value) in query_pairs(query)? {
        match key {
            "before" => before = Some(MessageId::parse(value).ok()?),
            "limit" => limit = value.parse::<usize>().ok()?.clamp(1, MAX_PAGE_LIMIT),
            _ => return None,
        }
    }
    Some(StreamRoute::Page {
        session_id,
        before,
        limit,
    })
}

pub fn route(request: &OpenRequest) -> Result<StreamRoute, u16> {
    let OpenRequest::Http { method, path, .. } = request else {
        return Err(FORBIDDEN);
    };
    if path.len() > MAX_TARGET {
        return Err(FORBIDDEN);
    }
    let (target, query) = path.split_once('?').unwrap_or((path.as_str(), ""));
    if !plain(target) {
        return Err(FORBIDDEN);
    }
    match (method.as_str(), target) {
        ("POST", ASK_PATH) if query.is_empty() => Ok(StreamRoute::Ask),
        ("GET", EVENTS_PATH) if query.is_empty() => Ok(StreamRoute::Events),
        ("GET", _) => page(target, query).ok_or(FORBIDDEN),
        _ => Err(FORBIDDEN),
    }
}
