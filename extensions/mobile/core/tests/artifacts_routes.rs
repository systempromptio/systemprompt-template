//! The pure half of the fork's artifact calls: paths, bodies and answers.

use serde_json::json;
use systemprompt_mobile_app::artifacts::{LiveFault, PutFault, routes};

#[test]
fn a_plain_document_joins_under_the_live_pages_route() {
    assert_eq!(
        routes::live_path("doc_1-a", "mcp/call").as_deref(),
        Some("/api/v1/documents/live-pages/doc_1-a/mcp/call")
    );
    assert_eq!(
        routes::content_path("doc_1").as_deref(),
        Some("/api/v1/documents/doc_1/content")
    );
}

#[test]
fn a_document_that_would_leave_the_route_is_refused() {
    for bad in ["", "../x", "a/b", "https://evil.example", "a?b", "//host"] {
        assert_eq!(routes::live_path(bad, "manifest"), None, "{bad}");
        assert_eq!(routes::content_path(bad), None, "{bad}");
    }
}

#[test]
fn the_decide_body_names_the_server_scope() {
    assert_eq!(
        routes::decide_body("systemprompt", true),
        json!({"scope": "mcp:systemprompt", "decision": "granted"})
    );
    assert_eq!(routes::decide_body("s", false)["decision"], "denied");
}

#[test]
fn a_read_carries_no_approval() {
    let body = routes::read_body("s", "t", &json!({"a": 1}));
    assert_eq!(body.get("approval"), None);
    assert_eq!(body["cache"], false);
    assert_eq!(body["input"], json!({"a": 1}));
}

#[test]
fn only_approval_required_asks_for_an_approval() {
    let answered = routes::answer(428, br#"{"error_key": "approval_required"}"#);
    assert!(answered.as_ref().is_err_and(routes::needs_approval));
    for other in [
        LiveFault::Code("blocked_by_policy".to_owned()),
        LiveFault::Code(routes::REAUTH.to_owned()),
        LiveFault::Offline,
        LiveFault::ToolError,
    ] {
        assert!(!routes::needs_approval(&other), "{other:?}");
    }
}

#[test]
fn a_call_is_never_served_from_the_cache() {
    let body = routes::call_body("s", "t", &json!({"a": 1}), &json!("g"));
    assert_eq!(body["cache"], false);
    assert_eq!(body["approval"], "g");
}

#[test]
fn a_refusal_carries_the_error_key_or_fails() {
    assert_eq!(
        routes::answer(403, br#"{"error_key":"consent_required"}"#),
        Err(LiveFault::Code("consent_required".to_owned()))
    );
    assert_eq!(routes::answer(500, b"oops"), Err(LiveFault::Failed));
    assert_eq!(
        routes::answer(401, br#"{"code":"unauthorized","message":"x"}"#),
        Err(LiveFault::Code("reauth".to_owned()))
    );
    assert_eq!(routes::answer(200, br#"{"ok":1}"#), Ok(json!({"ok": 1})));
}

#[test]
fn a_tool_error_is_not_data() {
    assert_eq!(
        routes::checked(json!({"isError": true})),
        Err(LiveFault::ToolError)
    );
}

#[test]
fn a_conflict_is_stale_and_a_commit_reads_the_revision() {
    assert_eq!(routes::committed(409, b"{}"), Err(PutFault::Stale(None)));
    assert_eq!(
        routes::committed(
            409,
            br#"{"error_key":"stale_base","detail":{"head_revision":"r9","base_revision":"r1"}}"#
        ),
        Err(PutFault::Stale(Some("r9".to_owned())))
    );
    assert_eq!(
        routes::committed(403, br#"{"error_key":"agent_forbidden"}"#),
        Err(PutFault::Refused(LiveFault::Code(
            "agent_forbidden".to_owned()
        )))
    );
    assert_eq!(
        routes::committed(401, b"{}"),
        Err(PutFault::Refused(LiveFault::Code("reauth".to_owned())))
    );
    assert_eq!(
        routes::committed(201, br#"{"revision":{"id":"r2"}}"#),
        Ok("r2".to_owned())
    );
    assert_eq!(
        routes::committed(200, b"{}"),
        Err(PutFault::Refused(LiveFault::Failed))
    );
    assert_eq!(
        routes::committed(500, b"{}"),
        Err(PutFault::Refused(LiveFault::Failed))
    );
}

#[test]
fn no_live_page_call_goes_without_a_context() {
    assert_eq!(routes::context_header(None), Err(LiveFault::NoContext));
    assert_eq!(routes::context_header(Some("")), Err(LiveFault::NoContext));
    assert_eq!(
        routes::context_header(Some("ctx_1")),
        Ok(("x-context-id", "ctx_1"))
    );
}
