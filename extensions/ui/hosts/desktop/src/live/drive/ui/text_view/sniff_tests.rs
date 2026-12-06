//! The text viewer's renderer pick, cap and gutter, case for case with
//! `DynWork`'s `text.test.ts`.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::drive::workspace::DocBody;

use super::body;
use super::sniff::{CAP, Textual, numbered, textual};

#[test]
fn text_by_its_type_whatever_the_name() {
    for (name, mime) in [
        ("export", "application/json"),
        ("feed", "application/ld+json; charset=utf-8"),
        ("config", "application/x-yaml"),
        ("sitemap", "application/rss+xml"),
        ("notes", "text/plain"),
        ("rows", "text/csv"),
    ] {
        assert_eq!(textual(name, mime, "file"), Some(Textual::Text), "{name}");
    }
    assert_eq!(
        textual("readme", "application/octet-stream", "text"),
        Some(Textual::Text)
    );
}

#[test]
fn text_by_its_extension_typed_as_anything() {
    for name in [
        "a.json", "b.YAML", "c.yml", "d.xml", "e.csv", "f.tsv", "g.log", "h.ini", "i.toml",
        "prod.env", "a.py", "b.ts", "c.tsx", "d.js", "e.sh", "f.sql", "g.css", "h.go", "i.rs",
        "j.java", "k.php", "l.rb",
    ] {
        assert_eq!(
            textual(name, "application/octet-stream", "file"),
            Some(Textual::Text),
            "{name}"
        );
    }
}

#[test]
fn other_viewers_keep_their_documents() {
    for (name, mime, format) in [
        ("page.html", "text/html", "html"),
        ("notes.md", "text/markdown", "markdown"),
        ("plan.docx", "application/octet-stream", "docx"),
        ("sheet.xlsx", "x", "xlsx"),
        ("odd.json", "application/pdf", "file"),
        ("photo.png", "image/png", "file"),
        ("song", "audio/mpeg", "file"),
        ("archive", "application/zip", "file"),
        ("legacy", "application/vnd.ms-excel", "file"),
    ] {
        assert_eq!(textual(name, mime, format), None, "{name}");
    }
    assert_eq!(
        textual("dump", "application/octet-stream", "file"),
        Some(Textual::Sniff)
    );
    assert_eq!(textual("Makefile", "", "file"), Some(Textual::Sniff));
}

#[test]
fn one_number_a_line_and_a_last_break_starts_none() {
    assert_eq!(numbered("a\nb\nc"), "1  a\n2  b\n3  c");
    assert_eq!(numbered("a\nb\n"), "1  a\n2  b");
    assert_eq!(numbered("a\n\n"), "1  a\n2  ");
    assert_eq!(numbered(""), "1  ");
    assert!(numbered(&"x\n".repeat(10)).starts_with(" 1  x"));
}

#[test]
fn the_viewer_shows_up_to_two_megabytes_then_sends_the_person_to_download() {
    assert_eq!(CAP, 2 * 1024 * 1024);
    let big = "a".repeat(CAP + 1);
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert!(matches!(
            body(&big, "big.txt", ("text", "text/plain"), locale),
            DocBody::Failed { .. }
        ));
    }
}

#[test]
fn a_json_name_is_laid_out_with_its_gutter_as_one_paragraph() {
    let said = body(
        r#"{"a":1}"#,
        "data.json",
        ("file", "application/octet-stream"),
        Locale::En,
    );
    let DocBody::Text(paras) = said else {
        panic!("text body")
    };
    assert_eq!(paras, vec!["1  {\n2    \"a\": 1\n3  }".to_owned()]);
}
