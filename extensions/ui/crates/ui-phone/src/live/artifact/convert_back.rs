//! The section's body as a kept artifact's wire body, for a written edit.

use systemprompt_artifact_wire as wire;
use systemprompt_ui_sections::artifact::ArtifactBody;

use super::convert::{cell_of, chart_of, control_of, picture_of, polarity_of, span_of};

#[must_use]
pub fn to_wire(body: &ArtifactBody) -> wire::Body {
    match body {
        ArtifactBody::Text { markdown } => wire::Body::Text {
            markdown: markdown.clone(),
        },
        ArtifactBody::Table { columns, rows } => wire::Body::Table {
            columns: columns
                .iter()
                .map(|c| wire::Column {
                    key: c.key.clone(),
                    label: c.label.clone(),
                    numeric: c.numeric,
                })
                .collect(),
            rows: rows
                .iter()
                .map(|r| r.iter().map(cell_of).collect())
                .collect(),
        },
        ArtifactBody::List { items } => wire::Body::List {
            items: items
                .iter()
                .map(|i| wire::ListItem {
                    title: i.title.clone(),
                    detail: i.detail.clone(),
                    done: i.done,
                })
                .collect(),
        },
        ArtifactBody::Chart {
            plot,
            x_label,
            y_label,
            series,
        } => wire::Body::Chart {
            kind: chart_of(*plot),
            x_label: x_label.clone(),
            y_label: y_label.clone(),
            series: series_to(series),
        },
        ArtifactBody::Form {
            fields,
            submit_label,
        } => wire::Body::Form {
            fields: fields_to(fields),
            submit_label: submit_label.clone(),
        },
        ArtifactBody::Metrics { tiles } => wire::Body::Metrics {
            tiles: tiles_to(tiles),
        },
        ArtifactBody::Dashboard { blocks } => wire::Body::Dashboard {
            blocks: blocks
                .iter()
                .map(|b| wire::Block {
                    title: b.title.clone(),
                    span: span_of(b.span),
                    body: to_wire(&b.body),
                })
                .collect(),
        },
        ArtifactBody::Image(p) => wire::Body::Image {
            source: picture_of(&p.source),
            alt: p.alt.clone(),
            caption: p.caption.clone(),
            width: p.width,
            height: p.height,
        },
    }
}

fn series_to(series: &[systemprompt_ui_sections::artifact::Series]) -> Vec<wire::Series> {
    series
        .iter()
        .map(|s| wire::Series {
            name: s.name.clone(),
            points: s
                .points
                .iter()
                .map(|p| wire::Point {
                    label: p.label.clone(),
                    value: p.value,
                })
                .collect(),
        })
        .collect()
}

fn fields_to(fields: &[systemprompt_ui_sections::artifact::Field]) -> Vec<wire::FormField> {
    fields
        .iter()
        .map(|f| wire::FormField {
            key: f.key.clone(),
            label: f.label.clone(),
            kind: control_of(&f.control),
            required: f.required,
            placeholder: f.placeholder.clone(),
        })
        .collect()
}

fn tiles_to(tiles: &[systemprompt_ui_sections::artifact::Tile]) -> Vec<wire::Tile> {
    tiles
        .iter()
        .map(|t| wire::Tile {
            label: t.label.clone(),
            value: cell_of(&t.value),
            unit: t.unit.clone(),
            delta: t.delta,
            good_when: t.good_when.map(polarity_of),
        })
        .collect()
}
