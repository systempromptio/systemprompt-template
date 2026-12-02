//! A block's inline text and its marks.
//!
//! The marks sit over byte ranges of the text and are kept in place as text
//! is inserted and cut.

use std::ops::Range;

/// What a mark is, without its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MarkKind {
    Bold,
    Italic,
    Underline,
    Strike,
    Code,
    Link,
    Mention,
}

impl MarkKind {
    // Why: typing at the end of a bold run continues it; a link, a code run
    // or a mention ends where it ends, as the web editor's marks do.
    const fn inclusive(self) -> bool {
        matches!(
            self,
            Self::Bold | Self::Italic | Self::Underline | Self::Strike
        )
    }
}

/// An inline mark: a style, a link's address or a mentioned person's id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EditMark {
    Bold,
    Italic,
    Underline,
    Strike,
    Code,
    Link(String),
    Mention(String),
}

impl EditMark {
    #[must_use]
    pub const fn kind(&self) -> MarkKind {
        match self {
            Self::Bold => MarkKind::Bold,
            Self::Italic => MarkKind::Italic,
            Self::Underline => MarkKind::Underline,
            Self::Strike => MarkKind::Strike,
            Self::Code => MarkKind::Code,
            Self::Link(_) => MarkKind::Link,
            Self::Mention(_) => MarkKind::Mention,
        }
    }
}

/// One mark over a byte range of a block's text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MarkSpan {
    pub range: Range<usize>,
    pub mark: EditMark,
}

impl MarkSpan {
    #[must_use]
    pub const fn new(range: Range<usize>, mark: EditMark) -> Self {
        Self { range, mark }
    }
}

/// A run of text with its marks, the content of a block or a table cell.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Inline {
    pub text: String,
    pub marks: Vec<MarkSpan>,
}

const fn shift(x: usize, cut: &Range<usize>) -> usize {
    if x <= cut.start {
        x
    } else if x >= cut.end {
        x - (cut.end - cut.start)
    } else {
        cut.start
    }
}

const fn touches(before: &Range<usize>, after: &Range<usize>) -> bool {
    after.start <= before.end
}

impl Inline {
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            marks: Vec::new(),
        }
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.text.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    // Why: a run at or after the insertion point moves right; an inclusive
    // run the point falls inside or ends at grows, so typing inside bold
    // stays bold; `marks` are the inserted text's own, relative to it.
    pub fn insert(&mut self, at: usize, s: &str, marks: &[MarkSpan]) {
        let len = s.len();
        self.text.insert_str(at, s);
        for m in &mut self.marks {
            if m.range.start >= at && !(m.range.start == at && m.range.end == at) {
                m.range.start += len;
                m.range.end += len;
            } else if m.range.end > at || (m.range.end == at && m.mark.kind().inclusive()) {
                m.range.end += len;
            }
        }
        for m in marks {
            let range = m.range.start + at..m.range.end + at;
            self.add_mark(range, m.mark.clone());
        }
        self.normalize();
    }

    #[must_use]
    pub fn slice(&self, range: Range<usize>) -> Self {
        let marks = self
            .marks
            .iter()
            .filter_map(|m| {
                let start = m.range.start.max(range.start);
                let end = m.range.end.min(range.end);
                (start < end)
                    .then(|| MarkSpan::new(start - range.start..end - range.start, m.mark.clone()))
            })
            .collect();
        Self {
            text: self.text[range].to_owned(),
            marks,
        }
    }

    pub fn cut(&mut self, range: Range<usize>) -> Self {
        let removed = self.slice(range.clone());
        self.text.replace_range(range.clone(), "");
        for m in &mut self.marks {
            m.range = shift(m.range.start, &range)..shift(m.range.end, &range);
        }
        self.normalize();
        removed
    }

    pub fn append(&mut self, other: &Self) {
        let at = self.text.len();
        self.text.push_str(&other.text);
        self.marks.extend(
            other
                .marks
                .iter()
                .map(|m| MarkSpan::new(m.range.start + at..m.range.end + at, m.mark.clone())),
        );
        self.normalize();
    }

    #[must_use]
    pub fn spans_of(&self, kind: MarkKind, range: &Range<usize>) -> Vec<MarkSpan> {
        self.slice(range.clone())
            .marks
            .into_iter()
            .filter(|m| m.mark.kind() == kind)
            .map(|m| {
                MarkSpan::new(
                    m.range.start + range.start..m.range.end + range.start,
                    m.mark,
                )
            })
            .collect()
    }

    #[must_use]
    pub fn covers(&self, kind: MarkKind, range: &Range<usize>) -> bool {
        let mut at = range.start;
        let mut spans = self.spans_of(kind, range);
        spans.sort_by_key(|m| m.range.start);
        for m in spans {
            if m.range.start > at {
                return false;
            }
            at = at.max(m.range.end);
        }
        at >= range.end && range.start < range.end
    }

    pub fn remove_mark(&mut self, range: &Range<usize>, kind: MarkKind) {
        let mut kept = Vec::with_capacity(self.marks.len());
        for m in self.marks.drain(..) {
            let overlaps = m.range.start < range.end && m.range.end > range.start;
            if m.mark.kind() != kind || !overlaps {
                kept.push(m);
                continue;
            }
            if m.range.start < range.start {
                kept.push(MarkSpan::new(m.range.start..range.start, m.mark.clone()));
            }
            if m.range.end > range.end {
                kept.push(MarkSpan::new(range.end..m.range.end, m.mark));
            }
        }
        self.marks = kept;
        self.normalize();
    }

    pub fn add_mark(&mut self, range: Range<usize>, mark: EditMark) {
        if range.start >= range.end {
            return;
        }
        self.remove_mark(&range, mark.kind());
        self.marks.push(MarkSpan::new(range, mark));
        self.normalize();
    }

    // Why: one canonical form, sorted, with no empty span and no two equal
    // marks touching, so two routes to the same text compare equal.
    fn normalize(&mut self) {
        let len = self.text.len();
        self.marks.retain_mut(|m| {
            m.range.end = m.range.end.min(len);
            m.range.start < m.range.end
        });
        self.marks.sort_by_key(|m| (m.mark.kind(), m.range.start));
        let mut out: Vec<MarkSpan> = Vec::with_capacity(self.marks.len());
        for m in self.marks.drain(..) {
            match out.last_mut() {
                Some(last) if last.mark == m.mark && touches(&last.range, &m.range) => {
                    last.range.end = last.range.end.max(m.range.end);
                },
                _ => out.push(m),
            }
        }
        self.marks = out;
    }
}
