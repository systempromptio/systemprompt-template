//! The text viewer's words: JSON laid out when it parses, by its format or
//! its type, with every token kept as written; anything else as it is.

use super::{is_json, shown};

const JSON: (&str, &str) = ("json", "application/json");

#[test]
fn json_is_known_by_its_format_or_its_type_whatever_its_name() {
    assert!(is_json("json", ""));
    assert!(is_json("", "application/json"));
    assert!(is_json("", "application/vnd.api+json"));
    assert!(!is_json("markdown", "text/markdown"));
    assert!(!is_json("", "text/plain"));
}

#[test]
fn json_that_parses_is_laid_out_two_spaces_a_level_with_empty_ones_on_their_line() {
    let said = shown(r#"{"a":1,"b":[1,2,{}],"c":{},"d":[ ]}"#, JSON);
    assert_eq!(
        said,
        "{\n  \"a\": 1,\n  \"b\": [\n    1,\n    2,\n    {}\n  ],\n  \"c\": {},\n  \"d\": []\n}"
    );
}

#[test]
fn laying_out_keeps_every_token_as_written() {
    let text = r#"{"big":12345678901234567890123,"k":1,"k":2,"s":"a,b:{c}[d]\"e\\","f":1.50e+2}"#;
    let said = shown(text, JSON);
    for token in [
        "12345678901234567890123",
        r#""k": 1"#,
        r#""k": 2"#,
        r#""a,b:{c}[d]\"e\\""#,
        "1.50e+2",
    ] {
        assert!(said.contains(token), "{token} in {said}");
    }
    let squeezed: String = said.chars().filter(|c| !c.is_whitespace()).collect();
    assert_eq!(
        squeezed,
        text.replace(' ', ""),
        "nothing but spacing changed"
    );
}

#[test]
fn json_that_does_not_parse_and_other_text_show_as_they_are() {
    for broken in [r#"{"a":1,"#, "{'a': 1}", r#"{"a":1} trailing"#, ""] {
        assert_eq!(shown(broken, JSON), broken);
    }
    let plain = "{\"a\":1}";
    assert_eq!(shown(plain, ("text", "text/plain")), plain);
}

#[test]
fn laid_out_json_is_one_paragraph_for_the_viewer() {
    assert!(!shown(r#"{"a":[1,2]}"#, JSON).contains("\n\n"));
}
