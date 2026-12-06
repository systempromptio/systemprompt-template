//! The artifact section's bodies as core's stored bodies.
//!
//! This is the way back for an edit written to the session store. Core stores
//! five kinds; a metrics, dashboard or image body has no stored form and gives
//! `None`.

use systemprompt_models::session::{self as stored};
use systemprompt_ui_sections::artifact::{ArtifactBody, Field, FieldControl, Plot, Series, Value};

fn cell(value: &Value) -> stored::Cell {
    match value {
        Value::Text(text) => stored::Cell::Text(text.clone()),
        Value::Number(n) => stored::Cell::Number(*n),
        Value::Bool(b) => stored::Cell::Bool(*b),
        Value::Empty => stored::Cell::Empty,
    }
}

const fn plot(plot: Plot) -> stored::ChartKind {
    match plot {
        Plot::Bar => stored::ChartKind::Bar,
        Plot::Line => stored::ChartKind::Line,
        Plot::Pie => stored::ChartKind::Pie,
    }
}

fn kind(control: &FieldControl) -> stored::FieldKind {
    match control {
        FieldControl::Text => stored::FieldKind::Text,
        FieldControl::Multiline => stored::FieldKind::Multiline,
        FieldControl::Number => stored::FieldKind::Number,
        FieldControl::Select { options } => stored::FieldKind::Select {
            options: options.clone(),
        },
        FieldControl::Checkbox => stored::FieldKind::Checkbox,
    }
}

fn field(field: &Field) -> stored::FormField {
    stored::FormField {
        key: field.key.clone(),
        label: field.label.clone(),
        kind: kind(&field.control),
        required: field.required,
        placeholder: field.placeholder.clone(),
    }
}

fn series(series: &Series) -> stored::Series {
    stored::Series {
        name: series.name.clone(),
        points: series
            .points
            .iter()
            .map(|p| stored::Point {
                label: p.label.clone(),
                value: p.value,
            })
            .collect(),
    }
}

#[must_use]
pub(crate) fn body(body: &ArtifactBody) -> Option<stored::ArtifactBody> {
    let stored = match body {
        ArtifactBody::Text { markdown } => stored::ArtifactBody::Text {
            markdown: markdown.clone(),
        },
        ArtifactBody::Table { columns, rows } => stored::ArtifactBody::Table {
            columns: columns
                .iter()
                .map(|c| stored::TableColumn {
                    key: c.key.clone(),
                    label: c.heading.clone(),
                    numeric: c.numeric,
                })
                .collect(),
            rows: rows
                .iter()
                .map(|row| row.iter().map(cell).collect())
                .collect(),
        },
        ArtifactBody::List { items } => stored::ArtifactBody::List {
            items: items
                .iter()
                .map(|i| stored::ListItem {
                    title: i.title.clone(),
                    detail: i.note.clone(),
                    done: i.done,
                })
                .collect(),
        },
        ArtifactBody::Chart {
            plot: p,
            x_label,
            y_label,
            series: all,
        } => stored::ArtifactBody::Chart {
            kind: plot(*p),
            x_label: x_label.clone(),
            y_label: y_label.clone(),
            series: all.iter().map(series).collect(),
        },
        ArtifactBody::Form {
            fields,
            submit_label,
        } => stored::ArtifactBody::Form {
            fields: fields.iter().map(field).collect(),
            submit_label: submit_label.clone(),
        },
        ArtifactBody::Metrics { .. } | ArtifactBody::Dashboard { .. } | ArtifactBody::Image(_) => {
            return None;
        },
    };
    Some(stored)
}
