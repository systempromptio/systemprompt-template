//! Projecting a tool result onto a body.
//!
//! A path that names nothing is reported with the keys that do exist at the
//! deepest object the walk reached, so an author sees the field they meant.
//! The body is absent only when the collection or text the projection reads
//! from is itself missing; a missing field inside it draws empty. A path read
//! inside each row of an empty collection is never checked: it is reported
//! as unverified, so a wrong column name is not taken for a right one.

use serde_json::Value;

use crate::binding::{Binding, ColumnPick, Projection, TilePick};
use crate::body::{Body, Cell, ChartKind, Column, ListItem, Point, Series, Tile};
use crate::path::{Path, Walk};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missing {
    pub path: String,
    pub nearest: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Projected {
    pub body: Option<Body>,
    pub missing: Vec<Missing>,
    pub unverified: Vec<String>,
}

#[derive(Default)]
struct Report {
    missing: Vec<Missing>,
    unverified: Vec<String>,
}

impl Report {
    // JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
    fn unchecked(&mut self, outer: &Path, found: &[Value], paths: &[&Path]) {
        if !found.is_empty() {
            return;
        }
        for path in paths {
            let shown = inner(outer, path);
            if !self.unverified.contains(&shown) {
                self.unverified.push(shown);
            }
        }
    }

    // JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
    fn lose(&mut self, shown: String, reached: &Value) {
        if self.missing.iter().any(|m| m.path == shown) {
            return;
        }
        let mut nearest: Vec<String> = reached
            .as_object()
            .map(|map| map.keys().cloned().collect())
            .unwrap_or_default();
        nearest.sort();
        self.missing.push(Missing {
            path: shown,
            nearest,
        });
    }

    // JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
    fn read<'a>(&mut self, path: &Path, shown: String, value: &'a Value) -> Option<&'a Value> {
        match path.walk(value) {
            Walk::Found(found) => Some(found),
            Walk::Lost { reached } => {
                self.lose(shown, reached);
                None
            },
        }
    }

    // JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
    fn array<'a>(&mut self, path: &Path, value: &'a Value) -> Option<&'a Vec<Value>> {
        let found = self.read(path, path.as_str().to_owned(), value)?;
        if let Some(items) = found.as_array() {
            return Some(items);
        }
        self.lose(path.as_str().to_owned(), found);
        None
    }
}

fn inner(outer: &Path, path: &Path) -> String {
    format!("{}[].{}", outer.as_str(), path.as_str())
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
pub fn cell(value: &Value) -> Cell {
    match value {
        Value::Null => Cell::Empty,
        Value::Bool(flag) => Cell::Bool(*flag),
        Value::Number(number) => number.as_f64().map_or(Cell::Empty, Cell::Number),
        Value::String(text) => Cell::Text(text.clone()),
        other => Cell::Text(other.to_string()),
    }
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
fn text(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| cell(value).shown(), str::to_owned)
}

fn numeric(found: Cell) -> Cell {
    match found {
        Cell::Text(raw) => raw
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map_or(Cell::Text(raw), Cell::Number),
        other => other,
    }
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
pub fn project(result: &Value, projection: &Projection) -> Projected {
    let mut report = Report::default();
    let body = match projection {
        Projection::Text { path } => {
            report
                .read(path, path.as_str().to_owned(), result)
                .map(|found| Body::Text {
                    markdown: text(found),
                })
        },
        Projection::Table { rows, columns } => table(&mut report, result, rows, columns),
        Projection::List {
            items,
            title,
            detail,
            done,
        } => list(
            &mut report,
            result,
            items,
            [Some(title), detail.as_ref(), done.as_ref()],
        ),
        Projection::Metrics { tiles } => Some(Body::Metrics {
            tiles: tiles
                .iter()
                .map(|pick| tile(&mut report, result, pick))
                .collect(),
        }),
        Projection::Chart {
            kind,
            points,
            label,
            value,
            series,
        } => chart(&mut report, result, *kind, [points, label, value], series),
    };
    Projected {
        body,
        missing: report.missing,
        unverified: report.unverified,
    }
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
fn list(
    report: &mut Report,
    result: &Value,
    items: &Path,
    [title, detail, done]: [Option<&Path>; 3],
) -> Option<Body> {
    let found = report.array(items, result)?;
    let picked: Vec<&Path> = [title, detail, done].into_iter().flatten().collect();
    report.unchecked(items, found, &picked);
    Some(Body::List {
        items: found
            .iter()
            .map(|item| ListItem {
                title: pick(report, items, title, item)
                    .map(text)
                    .unwrap_or_default(),
                detail: pick(report, items, detail, item).map(text),
                done: pick(report, items, done, item).and_then(Value::as_bool),
            })
            .collect(),
    })
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
fn pick<'a>(
    report: &mut Report,
    items: &Path,
    path: Option<&Path>,
    item: &'a Value,
) -> Option<&'a Value> {
    path.and_then(|p| report.read(p, inner(items, p), item))
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
fn chart(
    report: &mut Report,
    result: &Value,
    kind: ChartKind,
    [points, label, value]: [&Path; 3],
    series: &str,
) -> Option<Body> {
    let found = report.array(points, result)?;
    report.unchecked(points, found, &[label, value]);
    let points = found
        .iter()
        .filter_map(|point| {
            let label = report.read(label, inner(points, label), point).map(text)?;
            let shown = inner(points, value);
            let found = report.read(value, shown.clone(), point)?;
            if let Cell::Number(value) = numeric(cell(found)) {
                Some(Point { label, value })
            } else {
                report.lose(shown, &Value::Null);
                None
            }
        })
        .collect();
    Some(Body::Chart {
        kind,
        x_label: None,
        y_label: None,
        series: vec![Series {
            name: series.to_owned(),
            points,
        }],
    })
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
fn table(report: &mut Report, result: &Value, rows: &Path, columns: &[ColumnPick]) -> Option<Body> {
    let found = report.array(rows, result)?;
    let picked: Vec<&Path> = columns.iter().map(|pick| &pick.path).collect();
    report.unchecked(rows, found, &picked);
    let shaped = found
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|pick| {
                    let got = report
                        .read(&pick.path, inner(rows, &pick.path), row)
                        .map_or(Cell::Empty, cell);
                    if pick.numeric { numeric(got) } else { got }
                })
                .collect()
        })
        .collect();
    Some(Body::Table {
        columns: columns
            .iter()
            .map(|pick| Column {
                key: pick.key.clone(),
                label: pick.label.clone(),
                numeric: pick.numeric,
            })
            .collect(),
        rows: shaped,
    })
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
fn tile(report: &mut Report, result: &Value, pick: &TilePick) -> Tile {
    let value = report
        .read(&pick.value, pick.value.as_str().to_owned(), result)
        .map_or(Cell::Empty, cell);
    let delta = pick.delta.as_ref().and_then(|path| {
        let found = report.read(path, path.as_str().to_owned(), result)?;
        match numeric(cell(found)) {
            Cell::Number(change) => Some(change),
            _ => None,
        }
    });
    Tile {
        label: pick.label.clone(),
        value,
        unit: pick.unit.clone(),
        delta,
        good_when: pick.good_when,
    }
}

// JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
pub fn project_binding(result: &Value, binding: &Binding) -> Projected {
    project(result, &binding.projection)
}
