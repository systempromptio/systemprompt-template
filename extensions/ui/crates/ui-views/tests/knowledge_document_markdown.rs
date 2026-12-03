// The knowledge body's Markdown read into editor blocks and written back:
// the canonical form comes back byte for byte, marks survive, and text
// that looks like a marker stays text.

use systemprompt_ui_views::components::editor::{BlockKind, EditMark, Inline, MarkSpan};
use systemprompt_ui_views::knowledge::document::markdown::{
    read_inline, read_markdown, write_inline, write_markdown,
};

const SAMPLE: &str = "# Backups

Nightly **full** backups run at _02:00_ and are kept for `30` days. See [the runbook](https://example.test/runbook).

## Steps

1. Stop the writer
2. Take the snapshot
  - Check the ~~old~~ size
- [ ] Verify the copy
- [x] Tell <u>the team</u>

> Backups are tested
> every month.

```sh
pg_dump --format=custom
```

---

| Kind | Kept |
| --- | --- |
| Full | 30 days |
| Diff \\| inc | 7 days |

![Diagram](diagram.png)

A line with snake_case, a \\* star and [@Ana](mention:u1).
";

#[test]
fn the_canonical_form_round_trips() {
    let blocks = read_markdown(SAMPLE);
    assert_eq!(write_markdown(&blocks), SAMPLE);
}

#[test]
fn each_construct_reads_as_its_block() {
    let kinds: Vec<BlockKind> = read_markdown(SAMPLE).into_iter().map(|b| b.kind).collect();
    assert_eq!(kinds[0], BlockKind::Heading { level: 1 });
    assert_eq!(kinds[1], BlockKind::Paragraph);
    assert_eq!(kinds[3], BlockKind::Ordered { level: 1 });
    assert_eq!(kinds[5], BlockKind::Bullet { level: 2 });
    assert_eq!(
        kinds[6],
        BlockKind::Todo {
            level: 1,
            checked: false
        }
    );
    assert_eq!(
        kinds[7],
        BlockKind::Todo {
            level: 1,
            checked: true
        }
    );
    assert_eq!(kinds[8], BlockKind::Quote);
    assert_eq!(
        kinds[9],
        BlockKind::Code {
            language: Some("sh".to_owned())
        }
    );
    assert_eq!(kinds[10], BlockKind::Divider);
    assert!(matches!(kinds[11], BlockKind::Row { header: true, .. }));
    assert!(matches!(kinds[13], BlockKind::Row { header: false, .. }));
    assert_eq!(
        kinds[14],
        BlockKind::Opaque {
            label: "![Diagram](diagram.png)".to_owned()
        }
    );
    assert_eq!(kinds[15], BlockKind::Paragraph);
}

#[test]
fn inline_marks_read_and_write() {
    let read = read_inline("a **b _c_** [d](https://x.test) `e*f` [@Ana](mention:u1)");
    assert_eq!(read.text, "a b c d e*f @Ana");
    let has = |mark: EditMark| read.marks.iter().any(|m| m.mark == mark);
    assert!(has(EditMark::Bold));
    assert!(has(EditMark::Italic));
    assert!(has(EditMark::Code));
    assert!(has(EditMark::Link("https://x.test".to_owned())));
    assert!(has(EditMark::Mention("u1".to_owned())));
    assert_eq!(read_inline(&write_inline(&read)).text, read.text);
}

#[test]
fn overlapping_marks_survive_a_round_trip() {
    let inline = Inline {
        text: "one two three".to_owned(),
        marks: vec![
            MarkSpan::new(0..7, EditMark::Bold),
            MarkSpan::new(4..13, EditMark::Italic),
        ],
    };
    let back = read_inline(&write_inline(&inline));
    assert_eq!(back.text, inline.text);
    assert!(back.covers(
        systemprompt_ui_views::components::editor::MarkKind::Bold,
        &(0..7)
    ));
    assert!(back.covers(
        systemprompt_ui_views::components::editor::MarkKind::Italic,
        &(4..13)
    ));
}

#[test]
fn text_that_looks_like_a_marker_stays_text() {
    for text in [
        "# not a heading",
        "- not a list",
        "3. not a number",
        "> not a quote",
        "*stars* and `ticks`",
    ] {
        let para = vec![systemprompt_ui_views::components::editor::EditBlock::new(
            systemprompt_ui_views::components::editor::BlockKey(0),
            BlockKind::Paragraph,
            vec![Inline::plain(text)],
        )];
        let back = read_markdown(&write_markdown(&para));
        assert_eq!(back.len(), 1, "{text}");
        assert_eq!(back[0].kind, BlockKind::Paragraph, "{text}");
        assert_eq!(back[0].cells[0].text, text);
    }
}

#[test]
fn an_empty_body_is_one_empty_paragraph() {
    let blocks = read_markdown("");
    assert_eq!(blocks.len(), 1);
    assert_eq!(write_markdown(&blocks), "");
}

#[test]
fn common_markdown_reads_as_marks_and_unknown_syntax_is_not_escaped() {
    let read = read_inline("*one* and __two__");
    assert_eq!(read.text, "one and two");
    assert!(read.marks.iter().any(|m| m.mark == EditMark::Italic));
    assert!(read.marks.iter().any(|m| m.mark == EditMark::Bold));
    for src in ["A note[^1] and [a][b].", "About ~5 minutes."] {
        let blocks = read_markdown(src);
        assert_eq!(write_markdown(&blocks), format!("{src}\n"), "{src}");
    }
}

#[test]
fn front_matter_and_tilde_fences_are_kept() {
    let src = "---\ntitle: Backups\ntags: [ops]\n---\n\n~~~sh\nls\n~~~\n";
    let blocks = read_markdown(src);
    assert!(
        matches!(&blocks[0].kind, BlockKind::Opaque { label } if label.starts_with("---\ntitle"))
    );
    assert_eq!(
        blocks[1].kind,
        BlockKind::Code {
            language: Some("sh".to_owned())
        }
    );
    assert_eq!(
        write_markdown(&blocks),
        "---\ntitle: Backups\ntags: [ops]\n---\n\n```sh\nls\n```\n"
    );
}
