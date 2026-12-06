// A comment's body as the drawer reads it: mention tokens become chips
// with the person's current name, nothing is read as HTML, an image is a
// link, only https leaves the page, nesting stops at the reader's depth,
// lists and fenced code keep their shape; and the composer's note names
// who a reply will share the document with.

use systemprompt_ui_views::components::mention_field::Person;
use systemprompt_ui_views::drive::workspace::{
    Block, Inline, MAX_DEPTH, MAX_LABEL, composer_note, https_href, mention_name, parse_body,
    parse_inline, plain_text, unshared_mentions,
};

fn text(words: &str) -> Inline {
    Inline::Text(words.to_owned())
}

fn person(id: &str, name: &str) -> Person {
    Person {
        id: id.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn a_mention_token_is_a_chip_with_its_id() {
    assert_eq!(
        parse_inline("ask @[Ana Lee](user:u-1) now", 0, false),
        vec![
            text("ask "),
            Inline::Mention {
                label: "Ana Lee".to_owned(),
                id: Some("u-1".to_owned()),
            },
            text(" now"),
        ]
    );
}

#[test]
fn a_chip_shows_the_current_name_and_an_unknown_id_keeps_the_label() {
    let people = [person("u-1", "Ana Ruiz")];
    assert_eq!(mention_name("Ana", Some("u-1"), &people), "@Ana Ruiz");
    assert_eq!(mention_name("Zed", Some("u-9"), &people), "@Zed");
    let long = "n".repeat(MAX_LABEL + 30);
    let named = [person("u-2", &long)];
    assert_eq!(
        mention_name("x", Some("u-2"), &named).chars().count(),
        MAX_LABEL + 1
    );
    assert_eq!(plain_text("hi @[Ana](user:u-1)", &people), "hi @Ana Ruiz");
}

#[test]
fn a_token_with_a_label_over_the_cap_stays_text() {
    let body = format!("@[{}](user:u-1)", "a".repeat(MAX_LABEL + 1));
    assert!(
        parse_inline(&body, 0, false)
            .iter()
            .all(|n| !matches!(n, Inline::Mention { .. }))
    );
}

#[test]
fn an_email_after_at_is_one_mention_and_its_dots_never_split() {
    assert_eq!(
        parse_inline("@ana.ruiz@example.com ok", 0, false),
        vec![
            Inline::Mention {
                label: "ana.ruiz@example.com".to_owned(),
                id: None,
            },
            text(" ok"),
        ]
    );
    assert_eq!(
        parse_inline("mail a_b_c@example.com", 0, false),
        vec![text("mail a_b_c@example.com")]
    );
}

#[test]
fn html_is_never_read_and_stays_as_typed() {
    let body = "<b>hi</b> <script>alert(1)</script> <img src=x onerror=y>";
    assert_eq!(parse_body(body), vec![Block::Paragraph(vec![text(body)])]);
}

#[test]
fn an_image_becomes_a_link_after_its_bang() {
    assert_eq!(
        parse_inline("![chart](https://example.com/c.png)", 0, false),
        vec![
            text("!"),
            Inline::Link {
                href: "https://example.com/c.png".to_owned(),
                label: vec![text("chart")],
            },
        ]
    );
}

#[test]
fn only_https_leaves_the_page() {
    for body in [
        "[x](http://example.com)",
        "[x](javascript:alert(1))",
        "[x](data:text/html,hi)",
        "[x](mailto:a@example.com)",
        "[x](https:///nohost)",
    ] {
        assert!(
            parse_inline(body, 0, false)
                .iter()
                .all(|n| !matches!(n, Inline::Link { .. })),
            "{body} stays text"
        );
    }
    assert_eq!(
        https_href("HTTPS://Example.com"),
        Some("https://example.com/".to_owned())
    );
    assert_eq!(
        parse_inline("see https://example.com/a.", 0, false),
        vec![
            text("see "),
            Inline::Link {
                href: "https://example.com/a".to_owned(),
                label: vec![text("https://example.com/a")],
            },
            text("."),
        ]
    );
}

#[test]
fn bold_italic_and_code_and_snake_case_stays() {
    assert_eq!(
        parse_inline("**b** *i* `a*b*` snake_case_name", 0, false),
        vec![
            Inline::Strong(vec![text("b")]),
            text(" "),
            Inline::Em(vec![text("i")]),
            text(" "),
            Inline::Code("a*b*".to_owned()),
            text(" snake_case_name"),
        ]
    );
    assert_eq!(parse_inline("``open", 0, false), vec![text("``open")]);
}

fn depth(nodes: &[Inline]) -> usize {
    nodes
        .iter()
        .map(|n| match n {
            Inline::Strong(kids) | Inline::Em(kids) | Inline::Link { label: kids, .. } => {
                1 + depth(kids)
            },
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn nesting_stops_at_the_readers_depth() {
    let body = "*_*_*_*_*_x_*_*_*_*_*";
    assert!(depth(&parse_inline(body, 0, false)) <= MAX_DEPTH);
    let deep = format!("{}x{}", "**".repeat(40), "**".repeat(40));
    assert!(depth(&parse_inline(&deep, 0, false)) <= MAX_DEPTH);
}

#[test]
fn lists_and_fenced_code_keep_their_shape() {
    let body =
        "Steps:\n- one\n- two\n  more\n\n1. first\n2) second\n\n```\n<b>raw</b> **x**\n```\nafter";
    assert_eq!(
        parse_body(body),
        vec![
            Block::Paragraph(vec![text("Steps:")]),
            Block::List {
                ordered: false,
                items: vec![vec![text("one")], vec![text("two\nmore")]],
            },
            Block::List {
                ordered: true,
                items: vec![vec![text("first")], vec![text("second")]],
            },
            Block::Code("<b>raw</b> **x**".to_owned()),
            Block::Paragraph(vec![text("after")]),
        ]
    );
    assert_eq!(
        parse_body("```\nno close"),
        vec![Block::Code("no close".to_owned())]
    );
}

#[test]
fn the_note_names_who_a_reply_shares_with_and_holds_post_without_share() {
    let people = [person("u-ana", "Ana"), person("u-bram", "Bram")];
    let unshared = ["u-bram".to_owned()];
    let found = unshared_mentions("@Ana and @Bram, @Bram", &people, &unshared);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "u-bram");
    assert!(composer_note("@Ana only", &people, &unshared, true).is_none());
    let note = composer_note("@Bram look", &people, &unshared, true);
    assert_eq!(note.as_ref().map(|n| n.names.as_str()), Some("Bram"));
    assert_eq!(note.map(|n| n.blocked), Some(false));
    let held = composer_note("@Bram look", &people, &unshared, false);
    assert_eq!(held.map(|n| n.blocked), Some(true));
}
