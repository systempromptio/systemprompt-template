//! Ranking and grouping for the palette: case-insensitive subsequence
//! matching over an entry's label and group, contiguous runs and word starts
//! first, with the label characters that matched kept for emphasis. The
//! ranked entries are then listed under their groups, each group where its
//! best entry ranked.

use super::PaletteEntry;

// Why: a matched character scores this much, more after another match and
// at the start of a word, and each skipped character costs one, so tight
// matches rank first.
const HIT: i32 = 10;
const RUN: i32 = 12;
const WORD: i32 = 8;

/// One entry the query matches: its index among the entries and the
/// positions of the label's characters that matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub index: usize,
    pub matched: Vec<usize>,
}

/// A line of the palette's list: a group's header or an entry's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Header(String),
    Row(Hit),
}

// Why: The score of `needle` (lowercase) as a subsequence of `value`, with
// the character positions it matched, or none.
fn score(needle: &[char], value: &str) -> Option<(i32, Vec<usize>)> {
    let mut n = 0;
    let mut total = 0;
    let mut previous = false;
    let mut boundary = true;
    let mut matched = Vec::new();
    for (i, c) in value.chars().enumerate() {
        let lower = c.to_lowercase().next().unwrap_or(c);
        if n < needle.len() && lower == needle[n] {
            total += HIT + if previous { RUN } else { 0 } + if boundary { WORD } else { 0 };
            matched.push(i);
            previous = true;
            n += 1;
        } else {
            previous = false;
            total -= 1;
        }
        boundary = !c.is_alphanumeric();
    }
    (n == needle.len()).then_some((total, matched))
}

// Why: The entries a query lists, best first; every entry in order for an
// empty query.
#[must_use]
pub fn rank(entries: &[PaletteEntry], query: &str) -> Vec<Hit> {
    let needle: Vec<char> = query.trim().to_lowercase().chars().collect();
    if needle.is_empty() {
        return (0..entries.len())
            .map(|index| Hit {
                index,
                matched: Vec::new(),
            })
            .collect();
    }
    let mut hits: Vec<(i32, Hit)> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, e)| {
            let label = score(&needle, &e.label);
            let group = score(&needle, &e.group).map(|(s, _)| (s, Vec::new()));
            let (s, matched) = match (label, group) {
                (Some(l), Some(g)) => {
                    if l.0 >= g.0 {
                        l
                    } else {
                        g
                    }
                },
                (Some(l), None) => l,
                (None, Some(g)) => g,
                (None, None) => return None,
            };
            Some((s, Hit { index, matched }))
        })
        .collect();
    hits.sort_by_key(|(s, h)| (std::cmp::Reverse(*s), h.index));
    hits.into_iter().map(|(_, h)| h).collect()
}

// Why: The ranked hits under their group headers: groups in the order their
// best hit ranked, hits in rank order within a group.
#[must_use]
pub fn lines(entries: &[PaletteEntry], hits: Vec<Hit>) -> Vec<Line> {
    let mut groups: Vec<(&str, Vec<Hit>)> = Vec::new();
    for hit in hits {
        let group = entries[hit.index].group.as_str();
        match groups.iter_mut().find(|(g, _)| *g == group) {
            Some((_, list)) => list.push(hit),
            None => groups.push((group, vec![hit])),
        }
    }
    groups
        .into_iter()
        .flat_map(|(g, list)| {
            std::iter::once(Line::Header(g.to_owned())).chain(list.into_iter().map(Line::Row))
        })
        .collect()
}
