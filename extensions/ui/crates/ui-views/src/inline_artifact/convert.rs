//! The section's text, list and chart bodies as the kit's components, and a
//! table cell in the words the table shows.

use systemprompt_artifact_wire::{Column, ListItem};
use systemprompt_ui_components::chart::{self, Chart, ChartPoint, ChartSeries};
use systemprompt_ui_components::data_list::DataList;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::table;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactColumn, ArtifactListItem, ArtifactSay, BodyKind, Plot, Series, Value,
};

use super::strings::InlineWords as W;

// Why: a table and a form draw through their own modules; this draws the
// three kinds that need no state of their own.
pub(super) fn body<S: 'static>(
    t: &Tokens,
    locale: Locale,
    (key, title): (String, &str),
    body: &ArtifactBody,
) -> El {
    let empty = ArtifactSay::Empty.text(locale);
    match body {
        ArtifactBody::Text { markdown } if !markdown.trim().is_empty() => {
            Markdown::new(key, markdown.clone())
                .label(title.to_owned())
                .selectable(true)
                .view(t, |_: &mut S, _| {})
        },
        ArtifactBody::List { items } => DataList::new(key, title.to_owned())
            .items(items.iter().map(item).collect())
            .marks(W::Done.text(locale), W::NotDone.text(locale))
            .empty(empty)
            .build(t),
        ArtifactBody::Chart {
            plot,
            x_label,
            y_label,
            series,
        } => Chart::new(key, title.to_owned(), chart_kind(*plot))
            .series(series.iter().map(line).collect())
            .x_label(x_label.clone())
            .y_label(y_label.clone())
            .empty(empty)
            .build(t),
        ArtifactBody::Text { .. }
        | ArtifactBody::Table { .. }
        | ArtifactBody::Form { .. }
        | ArtifactBody::Metrics { .. }
        | ArtifactBody::Dashboard { .. }
        | ArtifactBody::Image(_) => EmptyState::new(key, empty).build(t),
    }
}

pub(super) fn column(c: &ArtifactColumn) -> Column {
    Column::new(c.key.clone(), c.heading.clone(), c.numeric)
}

fn item(i: &ArtifactListItem) -> ListItem {
    ListItem {
        title: i.title.clone(),
        detail: i.note.clone(),
        done: i.done,
    }
}

#[must_use]
pub(super) fn cell(locale: Locale, value: &Value) -> String {
    match value {
        Value::Text(words) => words.clone(),
        Value::Number(n) => table::figure(*n),
        Value::Bool(true) => W::Yes.text(locale).to_owned(),
        Value::Bool(false) => W::No.text(locale).to_owned(),
        Value::Empty => String::new(),
    }
}

// Why: a form field's text as it is typed: a figure in its plain form so
// it reads back as the person entered it.
#[must_use]
pub(super) fn typed(value: &Value) -> String {
    match value {
        Value::Text(words) => words.clone(),
        Value::Number(n) => format!("{n}"),
        Value::Bool(b) => b.to_string(),
        Value::Empty => String::new(),
    }
}

#[must_use]
pub(super) const fn kind_word(kind: BodyKind) -> ArtifactSay {
    match kind {
        BodyKind::Text => ArtifactSay::KindText,
        BodyKind::Table => ArtifactSay::KindTable,
        BodyKind::List => ArtifactSay::KindList,
        BodyKind::Chart => ArtifactSay::KindChart,
        BodyKind::Form => ArtifactSay::KindForm,
        BodyKind::Metrics => ArtifactSay::KindMetrics,
        BodyKind::Dashboard => ArtifactSay::KindDashboard,
        BodyKind::Image => ArtifactSay::KindImage,
    }
}

const fn chart_kind(plot: Plot) -> chart::ChartKind {
    match plot {
        Plot::Bar => chart::ChartKind::Bar,
        Plot::Line => chart::ChartKind::Line,
        Plot::Pie => chart::ChartKind::Pie,
    }
}

fn line(s: &Series) -> ChartSeries {
    ChartSeries {
        name: s.name.clone(),
        points: s
            .points
            .iter()
            .map(|p| ChartPoint {
                label: p.label.clone(),
                value: p.value,
            })
            .collect(),
    }
}
