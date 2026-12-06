//! A person's edit of a session artifact in place: what can be edited, the
//! edit itself, and what it did, as a note the agent is later told.

use super::body::{ArtifactBody, ArtifactColumn, ArtifactListItem, BodyKind, Value};
use super::versions::Shelf;

#[derive(Debug, Clone, PartialEq)]
pub enum EditOp {
    Tick {
        index: usize,
        done: bool,
    },
    RenameItem {
        index: usize,
        title: String,
    },
    AddItem {
        title: String,
    },
    RemoveItem {
        index: usize,
    },
    SetCell {
        row: usize,
        column: String,
        value: Value,
    },
    AddRow,
    RemoveRow {
        row: usize,
    },
    SetMarkdown {
        markdown: String,
    },
    Restore {
        version: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EditTarget {
    Cell { row: usize, column: String },
    Row { row: usize },
    Item { index: usize },
    Markdown,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EditFault {
    #[error("wrong kind")]
    WrongKind,
    #[error("no row {0}")]
    NoSuchRow(usize),
    #[error("no column {0}")]
    NoSuchColumn(String),
    #[error("no item {0}")]
    NoSuchItem(usize),
    #[error("not a number: {0}")]
    NotANumber(String),
    #[error("version {0} not held")]
    NotHeld(u32),
    #[error("unchanged")]
    Unchanged,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EditNote {
    Ticked {
        title: String,
    },
    Unticked {
        title: String,
    },
    Renamed {
        from: String,
        to: String,
    },
    Added {
        title: String,
    },
    Removed {
        title: String,
    },
    Cell {
        row: String,
        column: String,
        value: String,
    },
    RowAdded,
    RowRemoved {
        row: String,
    },
    Text,
    Restored {
        version: u32,
    },
}

#[must_use]
pub const fn editable(kind: BodyKind) -> bool {
    matches!(kind, BodyKind::Text | BodyKind::Table | BodyKind::List)
}

#[must_use]
pub const fn editable_now(art: &super::state::Artifact) -> bool {
    editable(art.kind) && !art.look.kept.bound()
}

pub fn apply(
    body: &ArtifactBody,
    op: &EditOp,
    shelf: &Shelf,
) -> Result<(ArtifactBody, EditNote), EditFault> {
    if let EditOp::Restore { version } = op {
        let shelved = shelf.get(*version).ok_or(EditFault::NotHeld(*version))?;
        if shelved.body == *body {
            return Err(EditFault::Unchanged);
        }
        let note = EditNote::Restored { version: *version };
        return Ok((shelved.body.clone(), note));
    }
    let mut next = body.clone();
    let note = match &mut next {
        ArtifactBody::List { items } => edit_list(items, op)?,
        ArtifactBody::Table { columns, rows } => edit_table(columns, rows, op)?,
        ArtifactBody::Text { markdown } => match op {
            EditOp::SetMarkdown { markdown: text } if text == markdown => {
                return Err(EditFault::Unchanged);
            },
            EditOp::SetMarkdown { markdown: text } => {
                markdown.clone_from(text);
                EditNote::Text
            },
            _ => return Err(EditFault::WrongKind),
        },
        _ => return Err(EditFault::WrongKind),
    };
    Ok((next, note))
}

fn edit_list(items: &mut Vec<ArtifactListItem>, op: &EditOp) -> Result<EditNote, EditFault> {
    match op {
        EditOp::Tick { index, done } => {
            let item = items.get_mut(*index).ok_or(EditFault::NoSuchItem(*index))?;
            if item.done == Some(*done) {
                return Err(EditFault::Unchanged);
            }
            item.done = Some(*done);
            let title = item.title.clone();
            Ok(if *done {
                EditNote::Ticked { title }
            } else {
                EditNote::Unticked { title }
            })
        },
        EditOp::RenameItem { index, title } => {
            let item = items.get_mut(*index).ok_or(EditFault::NoSuchItem(*index))?;
            let to = title.trim();
            if to.is_empty() || to == item.title {
                return Err(EditFault::Unchanged);
            }
            let from = std::mem::replace(&mut item.title, to.to_owned());
            Ok(EditNote::Renamed {
                from,
                to: to.to_owned(),
            })
        },
        EditOp::AddItem { title } => {
            let title = title.trim().to_owned();
            if title.is_empty() {
                return Err(EditFault::Unchanged);
            }
            let done = items
                .iter()
                .any(|item| item.done.is_some())
                .then_some(false);
            items.push(ArtifactListItem {
                title: title.clone(),
                note: None,
                done,
            });
            Ok(EditNote::Added { title })
        },
        EditOp::RemoveItem { index } => {
            if *index >= items.len() {
                return Err(EditFault::NoSuchItem(*index));
            }
            let title = items.remove(*index).title;
            Ok(EditNote::Removed { title })
        },
        _ => Err(EditFault::WrongKind),
    }
}

fn edit_table(
    columns: &[ArtifactColumn],
    rows: &mut Vec<Vec<Value>>,
    op: &EditOp,
) -> Result<EditNote, EditFault> {
    match op {
        EditOp::SetCell { row, column, value } => {
            let at = columns
                .iter()
                .position(|held| held.key == *column)
                .ok_or_else(|| EditFault::NoSuchColumn(column.clone()))?;
            let label = row_label(columns, rows, *row)?;
            let value = typed(value, columns[at].numeric)?;
            let cells = rows.get_mut(*row).ok_or(EditFault::NoSuchRow(*row))?;
            if cells.len() <= at {
                cells.resize(columns.len(), Value::Empty);
            }
            if cells[at] == value {
                return Err(EditFault::Unchanged);
            }
            let shown = value.to_string();
            cells[at] = value;
            Ok(EditNote::Cell {
                row: label,
                column: columns[at].heading.clone(),
                value: shown,
            })
        },
        EditOp::AddRow => {
            rows.push(vec![Value::Empty; columns.len()]);
            Ok(EditNote::RowAdded)
        },
        EditOp::RemoveRow { row } => {
            let label = row_label(columns, rows, *row)?;
            rows.remove(*row);
            Ok(EditNote::RowRemoved { row: label })
        },
        _ => Err(EditFault::WrongKind),
    }
}

// Why: a row is named by its first non-empty text cell, else its place.
fn row_label(
    columns: &[ArtifactColumn],
    rows: &[Vec<Value>],
    row: usize,
) -> Result<String, EditFault> {
    let cells = rows.get(row).ok_or(EditFault::NoSuchRow(row))?;
    let named = columns
        .iter()
        .zip(cells)
        .find(|(column, cell)| !column.numeric && !cell.is_empty())
        .map(|(_, cell)| cell.to_string());
    Ok(named.unwrap_or_else(|| (row + 1).to_string()))
}

fn typed(value: &Value, numeric: bool) -> Result<Value, EditFault> {
    match value {
        Value::Text(text) if numeric => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return Ok(Value::Empty);
            }
            trimmed
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .map(Value::Number)
                .ok_or_else(|| EditFault::NotANumber(text.clone()))
        },
        other => Ok(other.clone()),
    }
}
