//! Pure checks of the artifact tools: names, inputs, refusals and wording.

use serde_json::json;
use systemprompt_artifact_wire::{Missing, Path, Projection, project};

use super::actions::actions_of;
use super::bind::{binding_of, missing_text};
use super::keep::{clean, kept_of, places};
use super::policy::{PolicyView, parse};
use super::tools::{ActionsInput, BindInput, DESCRIPTIONS, KeepInput};

const POLICY: &str = "live_pages:\n  servers:\n    systemprompt:\n      display_name: systemprompt.io\n      tools:\n      - crm_search_deals\n";

// JSON: the artifact_keep body as an agent sends it
fn keep_input(body: serde_json::Value) -> KeepInput {
    KeepInput {
        title: "Q1 renewals".to_owned(),
        body,
        project: None,
        conversation: None,
        source: None,
    }
}

#[test]
fn folder_names_are_cleaned_and_bounded() {
    assert_eq!(clean(" a/b\\c ", "x"), "a-b-c");
    assert_eq!(clean("   ", "Chats"), "Chats");
    assert_eq!(clean(&"n".repeat(200), "x").chars().count(), 80);
    let (project, conversation) = places(&keep_input(json!({})), Some("ctx-1234567890"));
    assert_eq!(
        (project.as_str(), conversation.as_str()),
        ("Chats", "ctx-1234")
    );
}

#[test]
fn an_invalid_body_is_refused_before_any_write() {
    assert!(kept_of(&keep_input(json!({"type": "nope"})), None).is_err());
    let nested =
        json!({"type": "dashboard", "blocks": [{"body": {"type": "dashboard", "blocks": []}}]});
    assert!(kept_of(&keep_input(nested), None).is_err());
    assert!(kept_of(&keep_input(json!({"type": "text", "markdown": "ok"})), None).is_ok());
}

#[test]
fn a_wrong_path_names_the_real_fields() {
    let result = json!({"deals": [{"title": "A", "amount": 3}]});
    let projection = Projection::Text {
        path: Path::parse("deal.name").unwrap_or_else(|_| unreachable!()),
    };
    let projected = project(&result, &projection);
    let text = missing_text("crm_search_deals", &projected.missing);
    assert!(text.contains("deals"), "{text}");
    let text = missing_text(
        "t",
        &[Missing {
            path: "x.y".to_owned(),
            nearest: vec!["a".to_owned(), "b".to_owned()],
        }],
    );
    assert!(text.contains("`x.y` (fields there: a, b)") && text.contains("Nothing was written"));
}

#[test]
fn a_bad_projection_is_refused() {
    let input = BindInput {
        document_id: "d".to_owned(),
        server: "systemprompt".to_owned(),
        tool: "crm_search_deals".to_owned(),
        input: json!({}),
        projection: json!({"into": "nowhere"}),
        freshness: None,
    };
    assert!(binding_of(&input).is_err());
}

#[test]
fn the_policy_gives_readable_refusals() {
    let closed = PolicyView::default();
    assert!(
        closed
            .refusal("systemprompt", "crm_search_deals")
            .is_some_and(|r| r.contains("does not open"))
    );
    let open = parse(POLICY);
    assert!(open.allows("systemprompt", "crm_search_deals"));
    assert!(open.refusal("systemprompt", "crm_search_deals").is_none());
    let off = open
        .refusal("systemprompt", "crm_upsert_deal")
        .unwrap_or_default();
    assert!(
        off.contains("crm_upsert_deal") && off.contains("crm_search_deals"),
        "{off}"
    );
    assert_eq!(parse("not: [yaml"), PolicyView::default());
}

#[test]
fn actions_are_checked_against_the_policy() {
    let policy = parse(POLICY);
    let tool = |name: &str| ActionsInput {
        document_id: "d".to_owned(),
        actions: vec![
            json!({"id": "a", "label": "Run", "run": {"kind": "tool", "server": "systemprompt", "tool": name}}),
        ],
    };
    assert!(actions_of(&tool("crm_search_deals"), &policy).is_ok());
    assert!(actions_of(&tool("crm_upsert_deal"), &policy).is_err());
    let unlabeled = ActionsInput {
        document_id: "d".to_owned(),
        actions: vec![json!({"id": "a", "label": " ", "run": {"kind": "prompt", "text": "go"}})],
    };
    assert!(actions_of(&unlabeled, &policy).is_err());
}

#[test]
fn every_description_carries_the_choice_ladder() {
    for (name, text) in DESCRIPTIONS {
        for phrase in [
            "answer in chat",
            "ask one short question",
            "Never guess field names",
        ] {
            assert!(text.contains(phrase), "{name} lacks {phrase:?}");
        }
        assert!(text.len() >= 40, "{name}");
    }
}
