//! Answering a phone's stream: its head, its body, and event lines held
//! back for the sessions the desktop stopped sharing.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::remote_protocol::mux::StreamHeaders;

use super::peers::LinkState;
use super::wire::DeskEvent;

const CONTENT_TYPE: &str = "content-type";
pub(super) const JSON: &str = "application/json";
pub(super) const NDJSON: &str = "application/x-ndjson";
pub(super) const OK: u16 = 200;
pub(super) const NOT_FOUND: u16 = 404;
pub(super) const TOO_LARGE: u16 = 413;

pub(super) fn headers(kind: &str) -> StreamHeaders {
    let mut headers = StreamHeaders::new();
    headers.insert(CONTENT_TYPE.to_owned(), kind.to_owned());
    headers
}

pub(super) fn reply(state: &mut LinkState, stream: u32, status: u16, kind: &str, body: &[u8]) {
    if let Err(error) = state.peer.mux_mut().respond(stream, status, headers(kind)) {
        tracing::debug!(stream, %error, "a phone stream closed before its answer");
        return;
    }
    state.put(stream, body, true);
}

pub(super) fn push(state: &mut LinkState, events: &[DeskEvent]) {
    if let Some(stream) = state.events {
        for event in events {
            if event
                .session_id()
                .is_some_and(|session| state.withheld.contains(session))
            {
                continue;
            }
            state.put(stream, &event.line(), false);
        }
    }
}
