//! The page draws every kind with no network access.

#[path = "body.rs"]
mod body;

use systemprompt_artifact_wire::{Body, Cell, Column, ImageSource, KeptArtifact, page};

#[test]
fn the_page_has_a_closed_policy_and_reaches_nothing() {
    for kind in body::every_kind() {
        let html = page(&KeptArtifact::new("Kind", kind)).unwrap_or_default();
        assert!(html.contains("Content-Security-Policy"));
        assert!(html.contains("default-src 'none'"));
        assert!(!html.contains("http:") && !html.contains("https:"));
        assert!(!html.contains("fetch") && !html.contains("XMLHttpRequest"));
        for (at, _) in html.match_indices("src=") {
            assert!(html[at..].starts_with("src=\"data:image/"), "{html}");
        }
    }
}

#[test]
fn the_page_holds_every_title_and_cell() {
    let a = KeptArtifact::new(
        "Q4 & more",
        Body::Table {
            columns: vec![
                Column {
                    key: "a".to_owned(),
                    label: "Owner".to_owned(),
                    numeric: false,
                },
                Column {
                    key: "b".to_owned(),
                    label: "Spend".to_owned(),
                    numeric: true,
                },
            ],
            rows: vec![vec![Cell::Text("Ada <x>".to_owned()), Cell::Number(42.0)]],
        },
    );
    let html = page(&a).unwrap_or_default();
    for text in ["Q4 &amp; more", "Owner", "Spend", "Ada &lt;x&gt;", ">42<"] {
        assert!(html.contains(text), "{text}");
    }
}

#[test]
fn a_url_image_draws_its_alt_text_only() {
    let a = KeptArtifact::new(
        "Pic",
        Body::Image {
            source: ImageSource::Url {
                url: "https://example.com/a.png".to_owned(),
            },
            alt: "A chart".to_owned(),
            caption: Some("Made today".to_owned()),
            width: None,
            height: None,
        },
    );
    let html = page(&a).unwrap_or_default();
    assert!(!html.contains("<img"));
    assert!(html.contains("aria-label=\"A chart\"") && html.contains("Made today"));
}

#[test]
fn an_unsafe_inline_image_draws_alt_text() {
    let a = KeptArtifact::new(
        "Pic",
        Body::Image {
            source: ImageSource::Inline {
                media_type: "text/html".to_owned(),
                base64: "AA\"onerror".to_owned(),
            },
            alt: "x".to_owned(),
            caption: None,
            width: None,
            height: None,
        },
    );
    assert!(!page(&a).unwrap_or_default().contains("<img"));
}
