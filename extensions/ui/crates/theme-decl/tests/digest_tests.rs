use systemprompt_theme_decl::{canonical_json, digest, resolve, theme_schema};

use super::fixture::{FIXTURE, fixture, fixture_value, from_value};

fn reorder(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut reversed = serde_json::Map::new();
            for (key, item) in map.iter().rev() {
                reversed.insert(key.clone(), reorder(item));
            }
            serde_json::Value::Object(reversed)
        },
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.iter().map(reorder).collect())
        },
        other => other.clone(),
    }
}

#[test]
fn the_digest_is_lowercase_hex_sha256() {
    let value = digest(&fixture());
    assert_eq!(value.len(), 64);
    assert!(
        value
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    );
}

#[test]
fn key_order_and_whitespace_do_not_change_the_digest() {
    let original = digest(&fixture());
    let reordered = from_value(reorder(&fixture_value())).expect("reordered parses");
    assert_eq!(digest(&reordered), original);
    let compact: serde_json::Value = serde_json::from_str(FIXTURE).expect("json");
    let compact = serde_json::to_string(&compact).expect("serialises");
    let reparsed = serde_json::from_str(&compact).expect("compact parses");
    assert_eq!(digest(&reparsed), original);
}

#[test]
fn the_schema_hint_and_number_spelling_do_not_change_the_digest() {
    let original = digest(&fixture());
    let mut value = fixture_value();
    value["$schema"] = serde_json::json!("somewhere/else.json");
    value["space"]["md"] = serde_json::json!(8.0);
    value["metrics"]["row"] = serde_json::json!(28);
    assert_eq!(digest(&from_value(value).expect("parses")), original);
}

#[test]
fn a_changed_value_changes_the_digest() {
    let original = digest(&fixture());
    let mut value = fixture_value();
    value["space"]["md"] = serde_json::json!(9);
    assert_ne!(digest(&from_value(value).expect("parses")), original);
}

#[test]
fn the_canonical_form_is_sorted_and_compact() {
    let text = canonical_json(&fixture());
    assert!(!text.contains(' ') || text.contains("Segoe UI"));
    assert!(!text.contains('\n'));
    assert!(!text.contains("$schema"));
    assert!(text.starts_with("{\"css\":{"));
}

#[test]
fn resolve_reports_the_declaration_digest() {
    let decl = fixture();
    assert_eq!(resolve(&decl).expect("resolves").digest, digest(&decl));
}

#[test]
fn the_schema_names_every_top_level_key() {
    let schema = serde_json::to_value(theme_schema()).expect("schema serialises");
    let properties = schema["properties"].as_object().expect("properties");
    for key in [
        "$schema",
        "schema",
        "id",
        "name",
        "ramps",
        "schemes",
        "type",
        "space",
        "radius",
        "elevation",
        "motion",
        "glyphs",
        "metrics",
        "css",
        "elevation_dark",
        "extras",
        "gradients",
        "shadows",
        "space_extra",
        "radius_extra",
        "corners",
        "layout",
        "z",
        "waivers",
    ] {
        assert!(properties.contains_key(key), "{key}");
    }
    assert_eq!(schema["additionalProperties"], serde_json::json!(false));
}
