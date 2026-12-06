//! Core's stored artifacts as the artifact section's bodies, and a form's
//! values as core's cells.

use systemprompt_models::session::{self as stored, ArtifactKind};
use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactColumn, ArtifactListItem, BodyKind, Field, FieldControl, Plot, Point,
    Series, Value,
};

fn value(cell: &stored::Cell) -> Value {
    match cell {
        stored::Cell::Text(text) => Value::Text(text.clone()),
        stored::Cell::Number(n) => Value::Number(*n),
        stored::Cell::Bool(b) => Value::Bool(*b),
        stored::Cell::Empty => Value::Empty,
    }
}

fn cell(value: &Value) -> stored::Cell {
    match value {
        Value::Text(text) => stored::Cell::Text(text.clone()),
        Value::Number(n) => stored::Cell::Number(*n),
        Value::Bool(b) => stored::Cell::Bool(*b),
        Value::Empty => stored::Cell::Empty,
    }
}

#[must_use]
pub(crate) const fn kind(kind: ArtifactKind) -> BodyKind {
    match kind {
        ArtifactKind::Text => BodyKind::Text,
        ArtifactKind::Table => BodyKind::Table,
        ArtifactKind::List => BodyKind::List,
        ArtifactKind::Chart => BodyKind::Chart,
        ArtifactKind::Form => BodyKind::Form,
    }
}

const fn plot(kind: stored::ChartKind) -> Plot {
    match kind {
        stored::ChartKind::Bar => Plot::Bar,
        stored::ChartKind::Line => Plot::Line,
        stored::ChartKind::Pie => Plot::Pie,
    }
}

fn control(kind: &stored::FieldKind) -> FieldControl {
    match kind {
        stored::FieldKind::Text => FieldControl::Text,
        stored::FieldKind::Multiline => FieldControl::Multiline,
        stored::FieldKind::Number => FieldControl::Number,
        stored::FieldKind::Select { options } => FieldControl::Select {
            options: options.clone(),
        },
        stored::FieldKind::Checkbox => FieldControl::Checkbox,
    }
}

fn field(field: &stored::FormField) -> Field {
    Field {
        key: field.key.clone(),
        label: field.label.clone(),
        control: control(&field.kind),
        required: field.required,
        placeholder: field.placeholder.clone(),
    }
}

fn series(series: &stored::Series) -> Series {
    Series {
        name: series.name.clone(),
        points: series
            .points
            .iter()
            .map(|p| Point {
                label: p.label.clone(),
                value: p.value,
            })
            .collect(),
    }
}

#[must_use]
pub(crate) fn body(body: &stored::ArtifactBody) -> ArtifactBody {
    match body {
        stored::ArtifactBody::Text { markdown } => ArtifactBody::Text {
            markdown: markdown.clone(),
        },
        stored::ArtifactBody::Table { columns, rows } => ArtifactBody::Table {
            columns: columns
                .iter()
                .map(|c| ArtifactColumn {
                    key: c.key.clone(),
                    heading: c.label.clone(),
                    numeric: c.numeric,
                })
                .collect(),
            rows: rows
                .iter()
                .map(|row| row.iter().map(value).collect())
                .collect(),
        },
        stored::ArtifactBody::List { items } => ArtifactBody::List {
            items: items
                .iter()
                .map(|i| ArtifactListItem {
                    title: i.title.clone(),
                    note: i.detail.clone(),
                    done: i.done,
                })
                .collect(),
        },
        stored::ArtifactBody::Chart {
            kind,
            x_label,
            y_label,
            series: all,
        } => ArtifactBody::Chart {
            plot: plot(*kind),
            x_label: x_label.clone(),
            y_label: y_label.clone(),
            series: all.iter().map(series).collect(),
        },
        stored::ArtifactBody::Form {
            fields,
            submit_label,
        } => ArtifactBody::Form {
            fields: fields.iter().map(field).collect(),
            submit_label: submit_label.clone(),
        },
    }
}

#[must_use]
pub(crate) fn values(values: &[(String, Value)]) -> Vec<stored::FormValue> {
    values
        .iter()
        .map(|(key, v)| stored::FormValue {
            key: key.clone(),
            value: cell(v),
        })
        .collect()
}
