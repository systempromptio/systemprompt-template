//! The highlighted runs of a text snippet.
//!
//! Every case-insensitive match of
//! the query's words, overlapping matches merged, as plain and highlighted
//! parts in order. Case folding is ASCII so byte offsets hold.

mod strings;
mod view;

pub use view::Snippet;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

/// The part of a longer text a snippet shows, and whether text was cut
/// before and after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cut {
    pub text: String,
    pub before: bool,
    pub after: bool,
}

/// A run of the snippet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub hit: bool,
}

#[must_use]
pub fn runs(text: &str, query: &str) -> Vec<Run> {
    let folded = text.to_ascii_lowercase();
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for word in query.split_whitespace().map(str::to_ascii_lowercase) {
        let mut from = 0;
        while let Some(at) = folded[from..].find(&word) {
            let start = from + at;
            ranges.push((start, start + word.len()));
            from = start + word.len();
        }
    }
    ranges.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (start, end) in ranges {
        match merged.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    let mut out = Vec::new();
    let mut last = 0;
    for (start, end) in merged {
        if start > last {
            out.push(Run {
                text: text[last..start].to_owned(),
                hit: false,
            });
        }
        out.push(Run {
            text: text[start..end].to_owned(),
            hit: true,
        });
        last = end;
    }
    if last < text.len() {
        out.push(Run {
            text: text[last..].to_owned(),
            hit: false,
        });
    }
    out
}

// Why: as DynWork's Brain search: from the start of the sentence that holds
// the first match (the text's start when nothing matches), at most
// `length` characters.
#[must_use]
pub fn cut(text: &str, query: &str, length: usize) -> Cut {
    let folded = text.to_ascii_lowercase();
    let first = query
        .split_whitespace()
        .filter_map(|word| folded.find(&word.to_ascii_lowercase()))
        .min()
        .unwrap_or(0);
    let start = if first == 0 {
        0
    } else {
        text[..first].rfind(". ").map_or(0, |at| at + 2)
    };
    let rest = &text[start..];
    let end = rest
        .char_indices()
        .nth(length)
        .map_or(rest.len(), |(at, _)| at);
    Cut {
        text: rest[..end].to_owned(),
        before: start > 0,
        after: start + end < text.len(),
    }
}
