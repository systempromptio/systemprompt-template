//! The plain input a diff view takes: files of hunks of lines. A thin mirror
//! of the parsed diff the screen models carry, so this crate needs no engine;
//! the views fill it from that model.

use std::fmt::Write as _;

use crate::theme::rune_kit::diff::{FileDiff, parse};

/// What happened to a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffStatus {
    Added,
    Deleted,
    Modified,
    Renamed { from: String },
}

/// What a line of a hunk is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
}

/// One line of a hunk, without its line break.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub text: String,
}

impl DiffLine {
    pub fn new(kind: DiffLineKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }
}

/// A run of changes with its context, starting at 1-based line numbers on
/// each side. The counts follow from the lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffHunk {
    pub old_start: u32,
    pub new_start: u32,
    pub section: String,
    pub lines: Vec<DiffLine>,
}

/// Both sides of a file in full. With them the view diffs the texts itself
/// and folds the unchanged regions with controls to expand them; without
/// them it shows the hunks as given, with nothing to expand into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffContents {
    pub old: String,
    pub new: String,
}

/// One file's changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffFile {
    pub path: String,
    pub status: DiffStatus,
    pub hunks: Vec<DiffHunk>,
    pub contents: Option<DiffContents>,
}

impl DiffFile {
    pub fn new(path: impl Into<String>, status: DiffStatus) -> Self {
        Self {
            path: path.into(),
            status,
            hunks: Vec::new(),
            contents: None,
        }
    }

    #[must_use]
    pub fn hunk(mut self, hunk: DiffHunk) -> Self {
        self.hunks.push(hunk);
        self
    }

    #[must_use]
    pub fn contents(mut self, old: impl Into<String>, new: impl Into<String>) -> Self {
        self.contents = Some(DiffContents {
            old: old.into(),
            new: new.into(),
        });
        self
    }

    fn kit(&self) -> Vec<FileDiff> {
        let Some(c) = &self.contents else {
            return parse(&self.patch());
        };
        let p = Some(self.path.clone());
        let (old, new) = match &self.status {
            DiffStatus::Added => (None, p),
            DiffStatus::Deleted => (p, None),
            DiffStatus::Modified => (p.clone(), p),
            DiffStatus::Renamed { from } => (Some(from.clone()), p),
        };
        vec![FileDiff::between(old, new, &c.old, &c.new)]
    }

    pub fn patch(&self) -> String {
        let p = &self.path;
        let old = match &self.status {
            DiffStatus::Renamed { from } => from.as_str(),
            _ => p.as_str(),
        };
        let mut out = format!("diff --git a/{old} b/{p}\n");
        let (minus, plus) = match &self.status {
            DiffStatus::Added => {
                out.push_str("new file mode 100644\n");
                ("/dev/null".to_owned(), format!("b/{p}"))
            },
            DiffStatus::Deleted => {
                out.push_str("deleted file mode 100644\n");
                (format!("a/{p}"), "/dev/null".to_owned())
            },
            DiffStatus::Renamed { from } => {
                // Why: discard-ok: writing into a String cannot fail.
                let _ = write!(out, "rename from {from}\nrename to {p}\n");
                (format!("a/{from}"), format!("b/{p}"))
            },
            DiffStatus::Modified => (format!("a/{p}"), format!("b/{p}")),
        };
        if !self.hunks.is_empty() {
            // Why: discard-ok: writing into a String cannot fail.
            let _ = write!(out, "--- {minus}\n+++ {plus}\n");
        }
        for hunk in &self.hunks {
            hunk.write(&mut out);
        }
        out
    }
}

impl DiffHunk {
    pub fn new(old_start: u32, new_start: u32) -> Self {
        Self {
            old_start,
            new_start,
            section: String::new(),
            lines: Vec::new(),
        }
    }

    #[must_use]
    pub fn line(mut self, kind: DiffLineKind, text: impl Into<String>) -> Self {
        self.lines.push(DiffLine::new(kind, text));
        self
    }

    fn write(&self, out: &mut String) {
        let count = |skip: DiffLineKind| self.lines.iter().filter(|l| l.kind != skip).count();
        let (old_count, new_count) = (count(DiffLineKind::Added), count(DiffLineKind::Removed));
        let start = |start: u32, n: usize| {
            if n == 0 {
                start.saturating_sub(1)
            } else {
                start
            }
        };
        // Why: discard-ok: writing into a String cannot fail.
        let _ = write!(
            out,
            "@@ -{},{old_count} +{},{new_count} @@",
            start(self.old_start, old_count),
            start(self.new_start, new_count)
        );
        if !self.section.is_empty() {
            // Why: discard-ok: writing into a String cannot fail.
            let _ = write!(out, " {}", self.section);
        }
        out.push('\n');
        for line in &self.lines {
            let mark = match line.kind {
                DiffLineKind::Context => ' ',
                DiffLineKind::Added => '+',
                DiffLineKind::Removed => '-',
            };
            // Why: discard-ok: writing into a String cannot fail.
            let _ = writeln!(out, "{mark}{}", line.text);
        }
    }
}

// Why: rune-kit's file type cannot be built outside it: diffed from the
// contents when a file has them, read back from its patch text when it does
// not.
pub fn kit_files(files: &[DiffFile]) -> Vec<FileDiff> {
    files.iter().flat_map(DiffFile::kit).collect()
}
