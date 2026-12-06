//! A session artifact's body as the chat snapshot carries it.
//!
//! Core's `ArtifactBody` arrives as JSON text, decoded and turned into the
//! section's body so the phone draws it inline. Text that does not decode keeps
//! the reference.

use systemprompt_models::session as stored;
use systemprompt_artifact_wire::{Column, ListItem};
use systemprompt_ui_sections::artifact::{
    ArtifactBody, Field, FieldControl, Plot, Point, Series, Value,
};

fn value(cell: &stored::Cell) -> Value {
    match cell {
        stored::Cell::Text(text) => Value::Text(text.clone()),
        stored::Cell::Number(n) => Value::Number(*n),
        stored::Cell::Bool(b) => Value::Bool(*b),
        stored::Cell::Empty => Value::Empty,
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
fn body(body: &stored::ArtifactBody) -> ArtifactBody {
    match body {
        stored::ArtifactBody::Text { markdown } => ArtifactBody::Text {
            markdown: markdown.clone(),
        },
        stored::ArtifactBody::Table { columns, rows } => ArtifactBody::Table {
            columns: columns
                .iter()
                .map(|c| Column {
                    key: c.key.clone(),
                    label: c.label.clone(),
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
                .map(|i| ListItem {
                    title: i.title.clone(),
                    detail: i.detail.clone(),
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
pub fn decoded(json: &str) -> Option<ArtifactBody> {
    serde_json::from_str::<stored::ArtifactBody>(json)
        .ok()
        .map(|held| body(&held))
}
