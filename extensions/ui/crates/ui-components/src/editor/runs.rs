//! Byte-offset helpers for a block's text: character boundaries either side
//! of an offset, and bold runs kept in place across an insertion or a cut.

use std::ops::Range;

pub(super) fn floor_char(s: &str, i: usize) -> usize {
    let mut i = i.min(s.len());
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

pub(super) fn prev_char(s: &str, i: usize) -> usize {
    s[..i].char_indices().next_back().map_or(0, |(at, _)| at)
}

pub(super) fn next_char(s: &str, i: usize) -> usize {
    s[i..].chars().next().map_or(i, |c| i + c.len_utf8())
}

// Why: a run at or after the insertion point moves right; a run the point
// falls inside or ends at grows, so typing inside bold stays bold.
pub(super) fn runs_insert(runs: &mut [Range<usize>], at: usize, len: usize) {
    for r in runs.iter_mut() {
        if r.start >= at {
            r.start += len;
            r.end += len;
        } else if r.end >= at {
            r.end += len;
        }
    }
}

pub(super) fn runs_cut(runs: &mut Vec<Range<usize>>, cut: &Range<usize>) {
    let len = cut.end - cut.start;
    for r in runs.iter_mut() {
        let shift = |x: usize| {
            if x <= cut.start {
                x
            } else if x >= cut.end {
                x - len
            } else {
                cut.start
            }
        };
        *r = shift(r.start)..shift(r.end);
    }
    runs.retain(|r| r.start < r.end);
}
