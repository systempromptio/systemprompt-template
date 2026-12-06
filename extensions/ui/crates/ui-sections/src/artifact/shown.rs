//! The rows a table artifact shows: filtered, then sorted, from its look.

use std::cmp::Ordering;

use super::body::{ArtifactColumn, Value};
use super::state::{ArtifactLook, SortDir, Sorting};

#[derive(Debug, Clone, PartialEq)]
pub struct ShownRow {
    pub index: usize,
    pub cells: Vec<Value>,
}

#[must_use]
pub fn shown_rows(
    columns: &[ArtifactColumn],
    rows: &[Vec<Value>],
    look: &ArtifactLook,
) -> Vec<ShownRow> {
    let needle = look.filter.trim().to_lowercase();
    let mut shown: Vec<ShownRow> = rows
        .iter()
        .enumerate()
        .filter(|(_, cells)| {
            needle.is_empty()
                || cells
                    .iter()
                    .any(|cell| cell.to_string().to_lowercase().contains(&needle))
        })
        .map(|(index, cells)| ShownRow {
            index,
            cells: cells.clone(),
        })
        .collect();
    let at = look.sort.as_ref().and_then(|sort| {
        columns
            .iter()
            .position(|c| c.key == sort.column)
            .map(|at| (at, sort.dir))
    });
    if let Some((at, dir)) = at {
        shown.sort_by(|a, b| order(a.cells.get(at), b.cells.get(at), dir));
    }
    shown
}

fn order(a: Option<&Value>, b: Option<&Value>, dir: SortDir) -> Ordering {
    let a = a.filter(|v| !v.is_empty());
    let b = b.filter(|v| !v.is_empty());
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let natural = compare(a, b);
            match dir {
                SortDir::Ascending => natural,
                SortDir::Descending => natural.reverse(),
            }
        },
    }
}

fn compare(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.total_cmp(b),
        (Value::Number(_), _) => Ordering::Less,
        (_, Value::Number(_)) => Ordering::Greater,
        _ => a
            .to_string()
            .to_lowercase()
            .cmp(&b.to_string().to_lowercase()),
    }
}

// Why: what Copy puts on the clipboard: a header line, then the shown rows.
#[must_use]
pub fn table_text(columns: &[ArtifactColumn], shown: &[ShownRow]) -> String {
    let clean = |text: String| text.replace(['\t', '\n', '\r'], " ");
    let mut lines = vec![
        columns
            .iter()
            .map(|c| clean(c.heading.clone()))
            .collect::<Vec<_>>()
            .join("\t"),
    ];
    for row in shown {
        let cells: Vec<String> = row
            .cells
            .iter()
            .map(|cell| clean(cell.to_string()))
            .collect();
        lines.push(cells.join("\t"));
    }
    lines.join("\n")
}

// Why: a header press cycles none, ascending, descending, none; another
// column starts ascending.
#[must_use]
pub fn next_sort(current: Option<&Sorting>, column: &str) -> Option<Sorting> {
    let start = Sorting {
        column: column.to_owned(),
        dir: SortDir::Ascending,
    };
    match current {
        Some(sort) if sort.column == column => match sort.dir {
            SortDir::Ascending => Some(Sorting {
                dir: SortDir::Descending,
                ..start
            }),
            SortDir::Descending => None,
        },
        _ => Some(start),
    }
}
