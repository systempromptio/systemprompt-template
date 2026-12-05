//! Paths parse dotted keys and bracketed indexes, and refuse anything else.

use serde_json::json;
use systemprompt_artifact_wire::{Path, Step, WireError};

#[test]
fn good_paths_parse() {
    let path = Path::parse("a.b[0].c").ok();
    assert_eq!(
        path.as_ref().map(Path::steps),
        Some(
            &[
                Step::Key("a".to_owned()),
                Step::Key("b".to_owned()),
                Step::Index(0),
                Step::Key("c".to_owned())
            ][..]
        )
    );
    assert_eq!(path.as_ref().map(Path::as_str), Some("a.b[0].c"));
    assert_eq!(Path::parse("").ok().map(|p| p.steps().len()), Some(0));
    assert_eq!(Path::parse("[2][1]").ok().map(|p| p.steps().len()), Some(2));
}

#[test]
fn bad_paths_are_refused() {
    for bad in [
        ".a", "a.", "a..b", "a[", "a[x]", "a[]", "a]b", "a[-1]", "a[0]b",
    ] {
        assert_eq!(
            Path::parse(bad),
            Err(WireError::BadPath(bad.to_owned())),
            "{bad}"
        );
    }
}

#[test]
fn a_path_reads_a_value() {
    let value = json!({"a": {"b": [{"c": 7}]}});
    let found = Path::parse("a.b[0].c")
        .ok()
        .and_then(|p| p.get(&value).cloned());
    assert_eq!(found, Some(json!(7)));
    assert_eq!(
        Path::parse("").ok().and_then(|p| p.get(&value).cloned()),
        Some(value)
    );
}

#[test]
fn a_path_round_trips_as_a_string_and_refuses_bad_text() {
    let path: Result<Path, _> = serde_json::from_value(json!("rows[1].name"));
    assert_eq!(
        path.ok()
            .map(|p| serde_json::to_value(p).unwrap_or_default()),
        Some(json!("rows[1].name"))
    );
    assert!(serde_json::from_value::<Path>(json!("a..b")).is_err());
}
