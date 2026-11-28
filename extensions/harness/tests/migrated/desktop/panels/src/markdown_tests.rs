//! Transcript markdown kept as blocks while a reply streams: settled blocks
//! keep their cache keys, fences and list items stay whole, and any chunking
//! of the same text splits like the whole text.

use systemprompt_harness_shared::markdown::MarkdownDocument;

use crate::TestResult;

fn texts(document: &MarkdownDocument) -> Vec<String> {
    document
        .blocks()
        .iter()
        .map(|block| block.text().to_string())
        .collect()
}

fn keys(document: &MarkdownDocument) -> Vec<u64> {
    document.blocks().iter().map(|block| block.key()).collect()
}

#[test]
fn settled_blocks_keep_their_cache_keys_while_the_tail_streams() {
    let mut document = MarkdownDocument::from_text("# Title\n\nFirst paragraph.\n\nSecond");
    let before = keys(&document);
    document.push_str(" grows");
    document.push_str(" further.");
    let after = keys(&document);
    assert_eq!(before.len(), 3);
    assert_eq!(after.len(), 3);
    assert_eq!(before[..2], after[..2], "settled blocks keep their keys");
    assert!(
        document
            .blocks()
            .last()
            .is_some_and(|block| block.is_tail())
    );
    assert_eq!(texts(&document)[2], "Second grows further.");
}

#[test]
fn an_open_code_fence_stays_one_tail_block_until_it_closes() {
    let mut document = MarkdownDocument::from_text("Intro.\n\n```rust\nfn a() {}\n\n");
    let settled = keys(&document)[0];
    document.push_str("fn b() {}\n\nfn c() {}\n");
    assert_eq!(
        document.blocks().len(),
        2,
        "blank lines inside the fence do not split it"
    );
    document.push_str("```\n\nAfter.");
    let all = texts(&document);
    assert_eq!(all.len(), 3);
    assert!(all[1].starts_with("```rust") && all[1].ends_with("```"));
    assert_eq!(all[2], "After.");
    assert_eq!(keys(&document)[0], settled);
}

#[test]
fn fenced_code_inside_a_list_item_stays_in_that_item() {
    let text = "- step one\n\n  ```\n  code\n\n  more code\n  ```\n- step two\n";
    let document = MarkdownDocument::from_text(text);
    assert_eq!(
        document.blocks().len(),
        1,
        "one list block: {:?}",
        texts(&document)
    );
}

#[test]
fn prose_after_a_nested_fence_in_a_list_item_stays_in_the_item() {
    let text = "1. item\n   ```\n   x\n   ```\n\n   prose after the fence\n\nNext paragraph.";
    let document = MarkdownDocument::from_text(text);
    let all = texts(&document);
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(all[0].ends_with("prose after the fence"));
    assert_eq!(all[1], "Next paragraph.");
}

#[test]
fn a_late_reference_definition_resolves_across_the_whole_reply() {
    let mut document = MarkdownDocument::from_text("See [the docs][d].\n\nMore text.\n\n");
    assert_eq!(document.blocks().len(), 2);
    document.push_str("[d]: https://example.invalid/docs\n");
    assert_eq!(
        document.blocks().len(),
        1,
        "a definition keeps the reply in one block so the link resolves"
    );
}

#[test]
fn any_chunking_of_a_reply_splits_like_the_whole_reply() -> TestResult {
    let text = "# Head\n\nPara with *emphasis*\nand a lazy line.\n\n> quote\n\n```\nfenced\n\nstill fenced\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n- list\n\n  continued\n\nEnd.";
    let whole = texts(&MarkdownDocument::from_text(text));
    for size in [1, 2, 3, 5, 7, 13] {
        let mut document = MarkdownDocument::new();
        let mut rest = text;
        while !rest.is_empty() {
            let mut cut = size.min(rest.len());
            while !rest.is_char_boundary(cut) {
                cut += 1;
            }
            let (head, tail) = rest.split_at(cut);
            document.push_str(head);
            rest = tail;
        }
        assert_eq!(texts(&document), whole, "chunk size {size}");
        if document.text() != text {
            return Err(format!("chunk size {size} lost text").into());
        }
    }
    Ok(())
}

#[test]
fn pathological_replies_split_in_bounded_time() {
    let started = std::time::Instant::now();
    let cases = [
        "[".repeat(200_000),
        "*_".repeat(200_000),
        "`".repeat(100_000),
        "> ".repeat(100_000),
        std::iter::once("| a | b |\n|---|---|\n".to_owned())
            .chain((0..20_000).map(|row| format!("| {row} | x |\n")))
            .collect(),
    ];
    for text in &cases {
        let document = MarkdownDocument::from_text(text);
        assert!(!document.blocks().is_empty());
    }
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "splitting took {:?}",
        started.elapsed()
    );
}
