// A tool call's row: its version moves when the call settles under a part id
// that does not change, and an MCP call reads as the title its server gave
// with the server beside it, never as the model-facing id.

use systemprompt_models::session::{JsonMap, PartBody, ToolState};

use crate::conv::fixture::{Convo, NOW, Reply, done, obj, pending, running, text, tool};
use crate::conv::{BRAND, DESKTOP, SessionHost, find, has, run_at};

const START: i64 = NOW - 600_000;

fn convo(state: impl FnOnce(JsonMap) -> ToolState) -> Convo {
    let mut c = Convo::new(START);
    c.user("List the users.", &[]);
    let call = c.call();
    let input = obj(&[("filter", "active")]);
    c.reply(Reply::live(vec![
        text("Looking."),
        tool(call, "systemprompt_users", state(input)),
    ]));
    c
}

fn settled() -> ToolState {
    done(
        obj(&[("filter", "active")]),
        "3 users",
        "Users",
        obj(&[("server", "systemprompt"), ("tool", "users")]),
        40,
    )
}

fn drawn(state: ToolState) -> (String, Option<String>) {
    let mut host = SessionHost::new(BRAND, false);
    host.transcript = convo(|_| state).state();
    let rt = run_at(host, DESKTOP);
    let server = has(&rt, "tool-server").then(|| find(&rt, "tool-server").text.unwrap_or_default());
    (find(&rt, "tool-name").text.unwrap_or_default(), server)
}

#[test]
fn the_version_moves_when_a_tool_part_settles_under_its_own_key() {
    let mut c = convo(running);
    let before = c.rows();
    let key = before
        .rows
        .iter()
        .find(|r| matches!(r.kind, systemprompt_ui_views::transcript::RowKind::Tool(_)))
        .map(|r| r.key.clone())
        .expect("a tool row");
    let part = c.messages[1]
        .parts
        .iter_mut()
        .find(|p| matches!(p.body, PartBody::Tool { .. }))
        .expect("a tool part");
    let PartBody::Tool { state, .. } = &mut part.body else {
        unreachable!("found as a tool part");
    };
    **state = settled();
    let after = c.rows();
    assert!(after.rows.iter().any(|r| r.key == key), "the key stands");
    assert_ne!(before.version, after.version);
    assert_eq!(after.version, c.rows().version, "the version is stable");
}

#[test]
fn an_mcp_call_reads_as_its_title_with_the_server_beside_it() {
    let (name, server) = drawn(settled());
    assert_eq!(name, "Users");
    assert_eq!(server.as_deref(), Some("systemprompt"));
}

#[test]
fn an_mcp_call_without_a_title_reads_as_words_never_the_raw_id() {
    let state = ToolState::Running {
        input: obj(&[("filter", "active")]).into(),
        title: None,
        metadata: obj(&[("server", "systemprompt"), ("tool", "users")]),
        started: NOW - 5_000,
    };
    let (name, server) = drawn(state);
    assert_eq!(name, "Users");
    assert_eq!(server.as_deref(), Some("systemprompt"));
    let (pending_name, none) = drawn(pending(obj(&[("filter", "active")])));
    assert_eq!(pending_name, "Systemprompt users");
    assert_eq!(none, None);
}
