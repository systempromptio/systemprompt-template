//! Projection paths are rooted at the result's data.

use serde_json::json;
use systemprompt_artifact_wire::{
    Body, KeptArtifact, data_of, data_owned, decode_html, encode_html,
};

#[test]
fn structured_content_is_the_data() {
    let result = json!({"structuredContent": {"rows": [1]}, "content": []});
    assert_eq!(data_of(&result), &json!({"rows": [1]}));
    assert_eq!(data_owned(&result), json!({"rows": [1]}));
}

#[test]
fn a_json_text_block_is_the_data_when_there_is_no_structured_content() {
    let result = json!({"content": [
        {"type": "text", "text": "not json"},
        {"type": "text", "text": "{\"deals\": []}"}
    ]});
    assert_eq!(data_of(&result), &result);
    assert_eq!(data_owned(&result), json!({"deals": []}));
}

#[test]
fn a_plain_result_is_its_own_data() {
    let result = json!({"total": 3});
    assert_eq!(data_of(&result), &result);
    assert_eq!(data_owned(&result), result);
}

#[test]
fn undeclared_survives_the_island() {
    let mut a = KeptArtifact::new(
        "Plan",
        Body::Text {
            markdown: "x".to_owned(),
        },
    );
    a.undeclared = true;
    let back = encode_html(&a).and_then(|html| decode_html(&html));
    assert_eq!(back.map(|b| b.undeclared).ok(), Some(true));
    let plain = KeptArtifact::new(
        "Plan",
        Body::Text {
            markdown: "x".to_owned(),
        },
    );
    let json = serde_json::to_string(&plain).unwrap_or_default();
    assert!(!json.contains("undeclared"));
}
