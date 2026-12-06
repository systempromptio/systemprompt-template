//! A kept artifact's wire body as the section's body: the same kinds on both
//! sides, the phone's copy of the desktop's reading, so neither loses a field.

use systemprompt_artifact_wire as wire;
use systemprompt_artifact_wire::{Column, ListItem};
use systemprompt_ui_sections::artifact::{
    ArtifactBody, Block, BlockSpan, Field, FieldControl, Picture, PictureSource, Plot, Point,
    Polarity, Series, Tile, Value,
};

fn value(cell: &wire::Cell) -> Value {
    match cell {
        wire::Cell::Text(t) => Value::Text(t.clone()),
        wire::Cell::Number(n) => Value::Number(*n),
        wire::Cell::Bool(b) => Value::Bool(*b),
        wire::Cell::Empty => Value::Empty,
    }
}

pub(super) fn cell_of(value: &Value) -> wire::Cell {
    match value {
        Value::Text(t) => wire::Cell::Text(t.clone()),
        Value::Number(n) => wire::Cell::Number(*n),
        Value::Bool(b) => wire::Cell::Bool(*b),
        Value::Empty => wire::Cell::Empty,
    }
}

const fn plot(kind: wire::ChartKind) -> Plot {
    match kind {
        wire::ChartKind::Bar => Plot::Bar,
        wire::ChartKind::Line => Plot::Line,
        wire::ChartKind::Pie => Plot::Pie,
    }
}

pub(super) const fn chart_of(plot: Plot) -> wire::ChartKind {
    match plot {
        Plot::Bar => wire::ChartKind::Bar,
        Plot::Line => wire::ChartKind::Line,
        Plot::Pie => wire::ChartKind::Pie,
    }
}

const fn polarity(p: wire::Polarity) -> Polarity {
    match p {
        wire::Polarity::Higher => Polarity::Higher,
        wire::Polarity::Lower => Polarity::Lower,
    }
}

pub(super) const fn polarity_of(p: Polarity) -> wire::Polarity {
    match p {
        Polarity::Higher => wire::Polarity::Higher,
        Polarity::Lower => wire::Polarity::Lower,
    }
}

const fn span(s: wire::BlockSpan) -> BlockSpan {
    match s {
        wire::BlockSpan::One => BlockSpan::One,
        wire::BlockSpan::Two => BlockSpan::Two,
        wire::BlockSpan::Full => BlockSpan::Full,
    }
}

pub(super) const fn span_of(s: BlockSpan) -> wire::BlockSpan {
    match s {
        BlockSpan::One => wire::BlockSpan::One,
        BlockSpan::Two => wire::BlockSpan::Two,
        BlockSpan::Full => wire::BlockSpan::Full,
    }
}

fn control(c: &wire::FieldControl) -> FieldControl {
    match c {
        wire::FieldControl::Text => FieldControl::Text,
        wire::FieldControl::Multiline => FieldControl::Multiline,
        wire::FieldControl::Number => FieldControl::Number,
        wire::FieldControl::Select { options } => FieldControl::Select {
            options: options.clone(),
        },
        wire::FieldControl::Checkbox => FieldControl::Checkbox,
    }
}

pub(super) fn control_of(c: &FieldControl) -> wire::FieldControl {
    match c {
        FieldControl::Text => wire::FieldControl::Text,
        FieldControl::Multiline => wire::FieldControl::Multiline,
        FieldControl::Number => wire::FieldControl::Number,
        FieldControl::Select { options } => wire::FieldControl::Select {
            options: options.clone(),
        },
        FieldControl::Checkbox => wire::FieldControl::Checkbox,
    }
}

fn picture(source: &wire::ImageSource) -> PictureSource {
    match source {
        wire::ImageSource::Inline { media_type, base64 } => PictureSource::Inline {
            media_type: media_type.clone(),
            base64: base64.clone(),
        },
        wire::ImageSource::Document { id } => PictureSource::Document(id.clone()),
        wire::ImageSource::Url { url } => PictureSource::Url(url.clone()),
    }
}

pub(super) fn picture_of(source: &PictureSource) -> wire::ImageSource {
    match source {
        PictureSource::Inline { media_type, base64 } => wire::ImageSource::Inline {
            media_type: media_type.clone(),
            base64: base64.clone(),
        },
        PictureSource::Document(id) => wire::ImageSource::Document { id: id.clone() },
        PictureSource::Url(url) => wire::ImageSource::Url { url: url.clone() },
    }
}

#[must_use]
pub fn wire_body(body: &wire::Body) -> ArtifactBody {
    match body {
        wire::Body::Text { markdown } => ArtifactBody::Text {
            markdown: markdown.clone(),
        },
        wire::Body::Table { columns, rows } => ArtifactBody::Table {
            columns: columns
                .iter()
                .map(|c| Column {
                    key: c.key.clone(),
                    label: c.label.clone(),
                    numeric: c.numeric,
                })
                .collect(),
            rows: rows.iter().map(|r| r.iter().map(value).collect()).collect(),
        },
        wire::Body::List { items } => ArtifactBody::List {
            items: items
                .iter()
                .map(|i| ListItem {
                    title: i.title.clone(),
                    detail: i.detail.clone(),
                    done: i.done,
                })
                .collect(),
        },
        wire::Body::Chart {
            kind,
            x_label,
            y_label,
            series,
        } => ArtifactBody::Chart {
            plot: plot(*kind),
            x_label: x_label.clone(),
            y_label: y_label.clone(),
            series: series_of(series),
        },
        wire::Body::Form {
            fields,
            submit_label,
        } => ArtifactBody::Form {
            fields: fields_of(fields),
            submit_label: submit_label.clone(),
        },
        wire::Body::Metrics { tiles } => ArtifactBody::Metrics {
            tiles: tiles_of(tiles),
        },
        wire::Body::Dashboard { blocks } => ArtifactBody::Dashboard {
            blocks: blocks
                .iter()
                .map(|b| Block {
                    title: b.title.clone(),
                    span: span(b.span),
                    body: wire_body(&b.body),
                })
                .collect(),
        },
        wire::Body::Image {
            source,
            alt,
            caption,
            width,
            height,
        } => ArtifactBody::Image(Picture {
            source: picture(source),
            alt: alt.clone(),
            caption: caption.clone(),
            width: *width,
            height: *height,
        }),
    }
}

fn series_of(series: &[wire::Series]) -> Vec<Series> {
    series
        .iter()
        .map(|s| Series {
            name: s.name.clone(),
            points: s
                .points
                .iter()
                .map(|p| Point {
                    label: p.label.clone(),
                    value: p.value,
                })
                .collect(),
        })
        .collect()
}

fn fields_of(fields: &[wire::FormField]) -> Vec<Field> {
    fields
        .iter()
        .map(|f| Field {
            key: f.key.clone(),
            label: f.label.clone(),
            control: control(&f.kind),
            required: f.required,
            placeholder: f.placeholder.clone(),
        })
        .collect()
}

fn tiles_of(tiles: &[wire::Tile]) -> Vec<Tile> {
    tiles
        .iter()
        .map(|t| Tile {
            label: t.label.clone(),
            value: value(&t.value),
            unit: t.unit.clone(),
            delta: t.delta,
            good_when: t.good_when.map(polarity),
        })
        .collect()
}
