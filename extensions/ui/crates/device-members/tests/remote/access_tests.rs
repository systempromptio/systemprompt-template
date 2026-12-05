//! A phone opens its request, its event stream and a transcript page; every
//! other stream is refused before anything runs.

use systemprompt::identifiers::engine::{IdClock, MessageId, SessionId};
use systemprompt::remote_protocol::mux::{OpenRequest, StreamHeaders};
use systemprompt_device_members::remote::access::{FORBIDDEN, PAGE_LIMIT, StreamRoute, route};

fn http(method: &str, path: &str) -> OpenRequest {
    OpenRequest::Http {
        method: method.to_owned(),
        path: path.to_owned(),
        headers: StreamHeaders::new(),
    }
}

#[test]
fn the_request_and_the_event_stream_are_open_to_a_phone() {
    assert_eq!(route(&http("POST", "/v1/remote")), Ok(StreamRoute::Ask));
    assert_eq!(route(&http("GET", "/v1/events")), Ok(StreamRoute::Events));
}

#[test]
fn a_transcript_page_names_its_session_and_window() {
    let clock = IdClock::new();
    let session = SessionId::mint(&clock);
    let before = MessageId::mint(&clock);
    let path = format!("/v1/sessions/{session}/messages?before={before}&limit=10");
    assert_eq!(
        route(&http("GET", &path)),
        Ok(StreamRoute::Page {
            session_id: session.clone(),
            before: Some(before),
            limit: 10,
        })
    );
    let plain = format!("/v1/sessions/{session}/messages");
    assert_eq!(
        route(&http("GET", &plain)),
        Ok(StreamRoute::Page {
            session_id: session,
            before: None,
            limit: PAGE_LIMIT,
        })
    );
}

#[test]
fn everything_else_is_refused() {
    let clock = IdClock::new();
    let session = SessionId::mint(&clock);
    for (method, path) in [
        ("GET", "/api/pty"),
        ("POST", "/api/shell"),
        ("POST", "/v1/events"),
        ("GET", "/v1/remote"),
        ("DELETE", "/v1/remote"),
        ("GET", "/v1/remote/../events"),
        ("GET", "/v1/%65vents"),
        ("GET", "/v1/events?x=1"),
        ("POST", "/api/rpc/remote/pair"),
        ("GET", "/v1/sessions/not-a-session/messages"),
    ] {
        assert_eq!(
            route(&http(method, path)),
            Err(FORBIDDEN),
            "{method} {path}"
        );
    }
    let odd_query = format!("/v1/sessions/{session}/messages?limit=10&drop=1");
    assert_eq!(route(&http("GET", &odd_query)), Err(FORBIDDEN));
    let socket = OpenRequest::Ws {
        path: "/v1/events".to_owned(),
        headers: StreamHeaders::new(),
        protocols: Vec::new(),
    };
    assert_eq!(route(&socket), Err(FORBIDDEN));
}
