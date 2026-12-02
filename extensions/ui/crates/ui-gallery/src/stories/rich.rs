//! Markdown, code blocks and diffs.

use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::diff::{
    DiffFile, DiffHunk, DiffLayout, DiffLineKind, DiffStatus, DiffView, State as Diff, diff_state,
};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::story::{Gallery, Story, ignore, page};

const DOCUMENT: &str = "# Release notes\n\n## Changes\n\nSee [the docs](https://example.com/docs) for details.\n\n- Faster sync\n- Fewer prompts\n\n1. Update\n2. Restart\n\n| Model | Speed |\n|---|---|\n| Fast | High |\n\n```rust\nfn main() {}\n```\n";

const DIFF_FENCE: &str = "The patch:\n\n```diff\n-old line\n+new line\n```\n";

const PARTIAL: &str = "## Thinking\n\nThe answer so far, with a list:\n\n- first\n- sec";

const SOURCE: &str = "fn main() {\n    println!(\"hi\");\n}";

fn markdown(t: &Tokens, md: &Markdown) -> El {
    page(t, md.view(t, |_: &mut Gallery, _: &str| {}))
}

fn code(t: &Tokens, block: &CodeBlock) -> El {
    page(t, block.view(t, ignore))
}

fn rust() -> CodeBlock {
    CodeBlock::new("rust", SOURCE).language("rust")
}

pub(crate) fn diff(t: &Tokens, g: &Gallery) -> El {
    page(
        t,
        DiffView::new("diff", "Changes").view(
            g,
            t,
            |s: &Gallery| &s.diff,
            |s: &mut Gallery| &mut s.diff,
        ),
    )
}

#[expect(clippy::format_collect, reason = "test input text")]
fn modified() -> DiffFile {
    let old: String = (1..=40).map(|i| format!("line {i}\n")).collect();
    let new = old.replace("line 20\n", "line twenty\n");
    DiffFile::new("src/a.rs", DiffStatus::Modified).contents(old, new)
}

fn added() -> DiffFile {
    DiffFile::new("src/new.rs", DiffStatus::Added).hunk(
        DiffHunk::new(0, 1)
            .line(DiffLineKind::Added, "pub fn one() {}")
            .line(DiffLineKind::Added, "pub fn two() {}"),
    )
}

fn hunk_file(path: &str, status: DiffStatus) -> DiffFile {
    DiffFile::new(path, status).hunk(
        DiffHunk::new(1, 1)
            .line(DiffLineKind::Context, "use std::fs;")
            .line(DiffLineKind::Removed, "fn old() {}")
            .line(DiffLineKind::Added, "fn new() {}"),
    )
}

fn unified() -> Diff {
    diff_state(&[modified(), added()], DiffLayout::Unified)
}

fn split() -> Diff {
    diff_state(&[modified(), added()], DiffLayout::Split)
}

fn folded() -> Diff {
    diff_state(&[modified()], DiffLayout::Unified)
}

fn only_added() -> Diff {
    diff_state(&[added()], DiffLayout::Unified)
}

fn deleted() -> Diff {
    let file = DiffFile::new("src/gone.rs", DiffStatus::Deleted).hunk(
        DiffHunk::new(1, 0)
            .line(DiffLineKind::Removed, "pub fn gone() {}")
            .line(DiffLineKind::Removed, "pub fn also() {}"),
    );
    diff_state(&[file], DiffLayout::Unified)
}

fn renamed() -> Diff {
    let from = DiffStatus::Renamed {
        from: "src/before.rs".to_owned(),
    };
    diff_state(&[hunk_file("src/after.rs", from)], DiffLayout::Unified)
}

pub(crate) const STORIES: &[Story] = &[
    story!(
        "markdown/document",
        "Markdown",
        "reply",
        "A labelled reply with headings, lists, a table, a link as the one Tab stop and a code fence.",
        |t, _| markdown(
            t,
            &Markdown::new("reply", DOCUMENT).label("Assistant reply")
        )
    ),
    story!(
        "markdown/diff-fence",
        "Markdown, diff fence",
        "reply",
        "A reply holding a diff fence in the diff colours.",
        |t, _| markdown(
            t,
            &Markdown::new("reply", DIFF_FENCE).label("Assistant reply")
        )
    ),
    story!(
        "markdown/streaming",
        "Markdown, streaming",
        "reply",
        "A reply still arriving: the unfinished list item is shown as it stands.",
        |t, _| markdown(
            t,
            &Markdown::new("reply", PARTIAL)
                .label("Assistant reply")
                .streaming(true)
        )
    ),
    story!(
        "code/default",
        "Code block",
        "rust",
        "A rust block named by its language with an enabled copy button, unchecked.",
        |t, _| code(t, &rust())
    ),
    story!(
        "code/copied",
        "Code block, copied",
        "rust",
        "After a copy the button says Copied and is checked.",
        |t, _| code(t, &rust().copied(true))
    ),
    story!(
        "code/copy-disabled",
        "Code block, copy disabled",
        "rust",
        "The copy button disabled: no Tab stop.",
        |t, _| code(t, &rust().copy_disabled(true))
    ),
    story!(
        "code/no-language",
        "Code block, no language",
        "plain",
        "A block with no language is named plainly.",
        |t, _| code(t, &CodeBlock::new("plain", "output"))
    ),
    story!("diff/unified", "Diff, unified", "diff",
        "Two files in one column: a modified file with folded context and an added file.",
        diff unified),
    story!("diff/split", "Diff, split", "diff",
        "The same two files with old and new side by side.",
        diff split),
    story!("diff/folded", "Diff, folded region", "diff",
        "A file given in full: unchanged lines folded behind a control to show them.",
        diff folded),
    story!("diff/added", "Diff, added file", "diff",
        "An added file: every line added.",
        diff only_added),
    story!("diff/deleted", "Diff, deleted file", "diff",
        "A deleted file: every line removed.",
        diff deleted),
    story!("diff/renamed", "Diff, renamed file", "diff",
        "A renamed file with one change.",
        diff renamed),
];
