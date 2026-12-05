//! Capabilities come from the binding and actions, sorted and deduplicated.

use serde_json::{Value, json};
use systemprompt_artifact_wire::{
    Action, ActionRun, Binding, Body, Freshness, KeptArtifact, Path, Projection, Refresh,
    ServerTools, capabilities, manifest,
};

fn artifact(refresh: Refresh) -> KeptArtifact {
    let mut a = KeptArtifact::new(
        "Spend",
        Body::Text {
            markdown: String::new(),
        },
    );
    a.binding = Path::parse("summary").ok().map(|path| Binding {
        server: "crm".to_owned(),
        tool: "summary".to_owned(),
        input: Value::Null,
        projection: Projection::Text { path },
        freshness: Freshness {
            max_age_seconds: Some(60),
            refresh,
        },
    });
    let tool = |id: &str, server: &str, tool: &str| Action {
        id: id.to_owned(),
        label: id.to_owned(),
        run: ActionRun::Tool {
            server: server.to_owned(),
            tool: tool.to_owned(),
            input: Value::Null,
        },
        confirm: false,
    };
    a.actions = vec![
        tool("rerun", "crm", "summary"),
        tool("archive", "crm", "archive"),
        tool("post", "billing", "post"),
        Action {
            id: "ask".to_owned(),
            label: "Ask".to_owned(),
            run: ActionRun::Prompt {
                text: "Explain".to_owned(),
            },
            confirm: false,
        },
    ];
    a
}

#[test]
fn servers_are_sorted_and_deduplicated() {
    let found = capabilities(&artifact(Refresh::Manual));
    assert_eq!(
        found.servers,
        vec![
            ServerTools {
                server: "billing".to_owned(),
                tools: vec!["post".to_owned()]
            },
            ServerTools {
                server: "crm".to_owned(),
                tools: vec!["archive".to_owned(), "summary".to_owned()]
            },
        ]
    );
    assert!(found.refresh && !found.on_open);
    assert_eq!(
        found.actions,
        vec!["rerun".to_owned(), "archive".to_owned(), "post".to_owned()]
    );
    assert_eq!(found.prompts, vec!["ask".to_owned()]);
}

#[test]
fn refresh_on_open_is_flagged() {
    assert!(capabilities(&artifact(Refresh::OnOpen)).on_open);
}

#[test]
fn the_manifest_has_the_live_page_shape() {
    assert_eq!(
        manifest(&artifact(Refresh::Manual)),
        json!({"mcp": {"servers": [
            {"server": "billing", "tools": ["post"]},
            {"server": "crm", "tools": ["archive", "summary"]}
        ]}})
    );
    let plain = KeptArtifact::new(
        "x",
        Body::Text {
            markdown: String::new(),
        },
    );
    assert_eq!(manifest(&plain), json!({}));
    assert!(!capabilities(&plain).refresh);
}
