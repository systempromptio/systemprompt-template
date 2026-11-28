//! The MCP servers page: what shows before, during and after a load, and how a
//! server's status reads.

use std::collections::BTreeMap;

use systemprompt_engine::mcp::ServerStatus;
use systemprompt_harness_shared::Tone;
use systemprompt_harness_views::settings::mcp_model::{McpContent, status_view};

fn servers() -> McpContent {
    McpContent::Ready {
        servers: BTreeMap::from([("docs".to_owned(), ServerStatus::Connected { tools: 3 })]),
        managed: vec!["docs".to_owned()],
    }
}

#[test]
fn a_list_that_never_loaded_shows_loading_not_empty() {
    assert_eq!(McpContent::NoProject.reloading(), McpContent::Loading);
    assert_eq!(McpContent::Loading.reloading(), McpContent::Loading);
}

#[test]
fn a_failed_first_load_shows_the_failure_and_a_refresh_loads_again() {
    let failed = McpContent::settled::<&str>(Err("unreachable"));
    assert_eq!(failed, McpContent::Failed);
    assert_eq!(failed.reloading(), McpContent::Loading);
    let answered = McpContent::settled::<&str>(Ok((BTreeMap::new(), Vec::new())));
    assert!(matches!(answered, McpContent::Ready { .. }));
}

#[test]
fn servers_shown_stay_while_a_refresh_runs() {
    assert_eq!(servers().reloading(), servers());
}

#[test]
#[ignore = "parity ledger: a failed refresh replaces the servers shown with the failure"]
fn a_failed_refresh_keeps_the_servers_shown() {
    let refreshing = servers().reloading();
    assert!(matches!(refreshing, McpContent::Ready { .. }));
    assert_eq!(McpContent::settled::<&str>(Err("timed out")), servers());
}

#[test]
fn a_connecting_server_reads_as_still_changing() {
    let (tone, _, live) = status_view(&ServerStatus::Connecting);
    assert_eq!((tone, live), (Tone::Info, true));
    let (tone, label, live) = status_view(&ServerStatus::Failed {
        error: "refused".to_owned(),
    });
    assert_eq!((tone, live), (Tone::Danger, false));
    assert!(label.contains("refused"));
    assert!(McpContent::is_managed(&["docs".to_owned()], "docs"));
    assert!(!McpContent::is_managed(&["docs".to_owned()], "mine"));
}
