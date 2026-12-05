//! The island encodes, escapes and decodes back to the same artifact.

use systemprompt_artifact_wire::{
    Body, Cell, Column, KeptArtifact, Provenance, WireError, decode_html, encode_html, island,
};

fn sample(markdown: &str) -> KeptArtifact {
    let mut a = KeptArtifact::new(
        "Plan",
        Body::Text {
            markdown: markdown.to_owned(),
        },
    );
    a.provenance = Some(Provenance {
        session_id: "s".to_owned(),
        artifact_id: "a".to_owned(),
        version: 3,
    });
    a
}

#[test]
fn encode_then_decode_is_the_identity() {
    for body in [
        Body::Text {
            markdown: "plain".to_owned(),
        },
        Body::Table {
            columns: vec![Column {
                key: "k".to_owned(),
                label: "K".to_owned(),
                numeric: true,
            }],
            rows: vec![vec![Cell::Number(2.0)]],
        },
    ] {
        let a = KeptArtifact::new("T", body);
        assert_eq!(encode_html(&a).and_then(|h| decode_html(&h)), Ok(a));
    }
}

#[test]
fn the_island_cannot_be_closed_from_inside() {
    let a = sample("</script><!-- \u{2028} \u{2029} & >");
    let html = island(&a).unwrap_or_default();
    let inner = &html[..html.len() - "</script>".len()];
    assert!(!inner.contains("</"));
    assert!(!inner.contains("<!--"));
    assert!(!inner.contains('\u{2028}'));
    assert!(!inner.contains('\u{2029}'));
    assert!(inner.contains("\\u003c/script"));
    assert_eq!(encode_html(&a).and_then(|h| decode_html(&h)), Ok(a));
}

#[test]
fn a_page_without_an_island_is_refused() {
    assert_eq!(
        decode_html("<html><body>nothing</body></html>"),
        Err(WireError::NoIsland)
    );
}

#[test]
fn a_page_with_two_islands_is_refused() {
    let one = island(&sample("x")).unwrap_or_default();
    assert_eq!(
        decode_html(&format!("{one}{one}")),
        Err(WireError::TwoIslands)
    );
}

#[test]
fn bad_json_and_a_wrong_format_are_refused() {
    let broken = r#"<script type="application/json" id="sp-artifact">{nope</script>"#;
    assert!(matches!(decode_html(broken), Err(WireError::BadJson(_))));
    let other = r#"<script type="application/json" id="sp-artifact">{"format":"x/9"}</script>"#;
    assert_eq!(
        decode_html(other),
        Err(WireError::WrongFormat("x/9".to_owned()))
    );
}

#[test]
fn an_error_reads_as_a_sentence() {
    assert!(
        WireError::Nested { block: 2 }
            .to_string()
            .contains("block 2")
    );
}
