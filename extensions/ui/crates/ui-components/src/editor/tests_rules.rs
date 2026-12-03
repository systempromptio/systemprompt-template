//! Every markdown input rule of the web editor.
//!
//! Each typed a character at a time and undone by one Undo; and the rule
//! matchers on their own.

use super::fixture::paragraphs;
use super::model::{
    BlockKind, DocPos, EditDoc, EditMark, MarkKind, block_rule, link_rule, mark_rule,
};

fn typed(s: &str) -> EditDoc {
    let mut d = paragraphs(&[""]);
    for c in s.chars() {
        d.type_text(&c.to_string());
    }
    d
}

fn kind(d: &EditDoc) -> BlockKind {
    d.blocks()[0].kind.clone()
}

fn text(d: &EditDoc, i: usize) -> String {
    d.blocks()[i].cells[0].text.clone()
}

#[test]
fn a_line_start_names_the_block_kind() {
    let cases = [
        ("# ", BlockKind::Heading { level: 1 }),
        ("### ", BlockKind::Heading { level: 3 }),
        ("###### ", BlockKind::Heading { level: 6 }),
        ("- ", BlockKind::Bullet { level: 1 }),
        ("+ ", BlockKind::Bullet { level: 1 }),
        ("* ", BlockKind::Bullet { level: 1 }),
        ("1. ", BlockKind::Ordered { level: 1 }),
        ("42. ", BlockKind::Ordered { level: 1 }),
        ("> ", BlockKind::Quote),
        ("```", BlockKind::Code { language: None }),
        (
            "[] ",
            BlockKind::Todo {
                level: 1,
                checked: false,
            },
        ),
        (
            "[ ] ",
            BlockKind::Todo {
                level: 1,
                checked: false,
            },
        ),
        (
            "[x] ",
            BlockKind::Todo {
                level: 1,
                checked: true,
            },
        ),
    ];
    for (start, want) in cases {
        let mut d = typed(start);
        assert_eq!(kind(&d), want, "{start:?}");
        assert_eq!(text(&d, 0), "", "{start:?} leaves no marker text");
        d.type_text("x");
        assert_eq!(text(&d, 0), "x");
    }
    for no in ["####### ", "#x ", "1.x", "> x", "-x", "a- "] {
        assert_eq!(block_rule(no), None, "{no:?}");
    }
}

#[test]
fn three_dashes_make_a_divider_and_the_caret_moves_to_a_paragraph_after() {
    let d = typed("---");
    assert_eq!(kind(&d), BlockKind::Divider);
    assert_eq!(d.blocks().len(), 2);
    assert_eq!(d.blocks()[1].kind, BlockKind::Paragraph);
    assert_eq!(
        d.caret(),
        DocPos {
            block: 1,
            cell: 0,
            offset: 0
        }
    );
}

#[test]
fn undo_right_after_a_rule_gives_back_the_characters_typed() {
    let mut d = typed("# ");
    assert!(d.undo());
    assert_eq!(kind(&d), BlockKind::Paragraph);
    assert_eq!(text(&d, 0), "# ");
}

#[test]
fn closing_delimiters_mark_the_words_they_close() {
    let cases = [
        ("a **bold**", "a bold", EditMark::Bold, 2..6),
        ("a *it*", "a it", EditMark::Italic, 2..4),
        ("a `code`", "a code", EditMark::Code, 2..6),
        ("a ~~gone~~", "a gone", EditMark::Strike, 2..6),
    ];
    for (input, want, mark, range) in cases {
        let d = typed(input);
        assert_eq!(text(&d, 0), want, "{input:?}");
        let cell = &d.blocks()[0].cells[0];
        assert!(
            cell.covers(mark.kind(), &range),
            "{input:?}: {:?}",
            cell.marks
        );
    }
    assert_eq!(mark_rule("a ****"), None);
    assert_eq!(mark_rule("plain*"), None);
}

#[test]
fn an_address_before_a_space_becomes_a_link() {
    let d = typed("see https://example.com/a now");
    let cell = &d.blocks()[0].cells[0];
    assert!(cell.covers(MarkKind::Link, &(4..25)), "{:?}", cell.marks);
    assert!(!cell.covers(MarkKind::Link, &(25..26)));
    let d = typed("www.example.org, ");
    assert!(d.blocks()[0].cells[0].covers(MarkKind::Link, &(0..15)));
    assert_eq!(link_rule("http://localhost "), None);
    assert_eq!(link_rule("plain words "), None);
    let (range, href) = link_rule("go www.a.io ").unwrap_or_else(|| panic!("a link"));
    assert_eq!((range, href.as_str()), (3..11, "https://www.a.io"));
}

#[test]
fn a_space_after_a_multi_byte_space_does_not_split_a_character() {
    assert_eq!(link_rule("ab\u{a0} "), None);
    assert_eq!(link_rule("a\u{3000}b "), None);
    let (range, href) = link_rule("x\u{a0}www.a.com ").unwrap_or_else(|| panic!("a link"));
    assert_eq!((range, href.as_str()), (3..12, "https://www.a.com"));
    let (range, _) = link_rule("\u{3000}www.a.com ").unwrap_or_else(|| panic!("a link"));
    assert_eq!(range, 3..12);
    let d = typed("ab\u{a0} ");
    assert_eq!(text(&d, 0), "ab\u{a0} ");
}

#[test]
fn rules_do_not_fire_inside_code_or_away_from_a_paragraph_start() {
    let mut d = typed("```");
    d.type_text("# ");
    assert_eq!(text(&d, 0), "# ");
    let d = typed("x # ");
    assert_eq!(kind(&d), BlockKind::Paragraph);
}
