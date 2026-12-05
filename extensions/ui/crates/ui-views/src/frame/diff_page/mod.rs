//! A changed file's diff as a page in the frame's content area, from the
//! patch the engine keeps: hunk headers, numbered lines, and unchanged runs
//! within a hunk folded behind a control that opens them. The rows are laid
//! out from the parsed patch once, and again only when a fold opens.

mod view;

pub use view::{DiffHost, diff_page};

use std::collections::BTreeSet;

use systemprompt_models::session::diff::{DiffLine, Hunk, Patch, Segment, fold_unchanged};
use systemprompt_ui_components::locale::Locale;

// Why: the most lines a diff page lays out. Past it the page says how many
// it shows, so a very large diff cannot stall a frame; the list is virtual
// as well, so only the rows on screen are built.
pub const MAX_LINES: usize = 20_000;
const KEEP: usize = 3;
const MIN_HIDDEN: usize = 4;

/// One row of a diff page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffRow {
    Hunk(String),
    Line(DiffLine),
    Folded { fold: usize, hidden: usize },
    Cut,
}

/// The diff the page shows: the file, its counts and its rows, and the
/// language its words are in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiffPage {
    pub path: String,
    pub added: usize,
    pub removed: usize,
    pub binary: bool,
    pub rows: Vec<DiffRow>,
    pub version: u64,
    pub locale: Locale,
    expanded: BTreeSet<usize>,
    patch: Patch,
}

impl DiffPage {
    #[must_use]
    pub fn new(file: impl Into<String>, text: &str, binary: bool) -> Self {
        let patch = Patch::parse(text);
        let stat = patch.stat();
        let mut page = Self {
            path: file.into(),
            added: stat.added,
            removed: stat.removed,
            binary,
            patch,
            ..Self::default()
        };
        page.lay_out();
        page
    }

    pub fn expand(&mut self, fold: usize) {
        if self.expanded.insert(fold) {
            self.lay_out();
        }
    }

    fn lay_out(&mut self) {
        let mut rows = Vec::new();
        let mut shown = 0;
        let mut folds = 0;
        'hunks: for hunk in self.patch.files.iter().flat_map(|file| file.hunks.iter()) {
            rows.push(DiffRow::Hunk(header(hunk)));
            for segment in fold_unchanged(&hunk.lines, KEEP, MIN_HIDDEN) {
                let range = match segment {
                    Segment::Lines(range) => range,
                    Segment::Folded(range) => {
                        let fold = folds;
                        folds += 1;
                        if !self.expanded.contains(&fold) {
                            rows.push(DiffRow::Folded {
                                fold,
                                hidden: range.len(),
                            });
                            continue;
                        }
                        range
                    },
                };
                for line in hunk.lines.get(range).unwrap_or_default() {
                    if shown == MAX_LINES {
                        rows.push(DiffRow::Cut);
                        break 'hunks;
                    }
                    rows.push(DiffRow::Line(line.clone()));
                    shown += 1;
                }
            }
        }
        self.rows = rows;
        self.version = self.version.wrapping_add(1);
    }
}

fn header(hunk: &Hunk) -> String {
    let ranges = format!(
        "@@ -{},{} +{},{} @@",
        hunk.old_start, hunk.old_len, hunk.new_start, hunk.new_len
    );
    if hunk.section.is_empty() {
        ranges
    } else {
        format!("{ranges} {}", hunk.section)
    }
}
