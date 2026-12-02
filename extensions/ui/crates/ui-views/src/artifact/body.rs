//! An artifact's body as the component for its kind: the agent's Markdown,
//! a data table, a list, a chart or a form, mapped from the pane's model.

use std::rc::Rc;
use systemprompt_identifiers::ArtifactId;

use systemprompt_ui_components::chart::{self, Chart, ChartPoint, ChartSeries};
use systemprompt_ui_components::data_list::{DataItem, DataList};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::form::{
    self, FieldValue, FormDraft, FormEvents, FormView, FormWords,
};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::table::{self, DataTable};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::model::{
    ArtifactBody, ArtifactView, Cell, ChartKind, FieldKind, FormField, FormSubmission, FormValue,
    ListItem, Series, TableColumn,
};
use super::strings::ArtifactWords as W;
use super::{ArtifactHost, ArtifactIntent, SUBMIT_KEY, body_key, strings};

pub(super) fn body<S: 'static>(
    t: &Tokens,
    view: &ArtifactView,
    draft: &FormDraft,
    layer: &mut Vec<El>,
    host: ArtifactHost<S>,
) -> El {
    let locale = view.locale;
    let key = body_key(view.body.kind());
    let title = view.title.clone();
    match &view.body {
        ArtifactBody::Text { markdown } if markdown.trim().is_empty() => {
            EmptyState::new(key, W::EmptyText.text(locale)).build(t)
        },
        ArtifactBody::Text { markdown } => Markdown::new(key, markdown.clone())
            .label(title)
            .selectable(true)
            .view(t, |_: &mut S, _| {}),
        ArtifactBody::Table { columns, rows } => DataTable::new(key, title)
            .columns(columns.iter().map(column).collect())
            .rows(
                rows.iter()
                    .map(|r| r.iter().map(|c| words(locale, c)).collect())
                    .collect(),
            )
            .caption(strings::rows(locale, rows.len()))
            .empty(W::EmptyTable.text(locale))
            .build(t),
        ArtifactBody::List { items } => DataList::new(key, title)
            .items(items.iter().map(item).collect())
            .marks(W::Done.text(locale), W::NotDone.text(locale))
            .empty(W::EmptyList.text(locale))
            .build(t),
        ArtifactBody::Chart {
            kind,
            x_label,
            y_label,
            series,
        } => Chart::new(key, title, chart_kind(*kind))
            .series(series.iter().map(line).collect())
            .x_label(x_label.clone())
            .y_label(y_label.clone())
            .empty(W::EmptyChart.text(locale))
            .build(t),
        ArtifactBody::Form {
            fields,
            submit_label,
        } => FormView::new(key, title, form_words(locale))
            .fields(fields.iter().map(field).collect())
            .submit_label(submit_label.clone())
            .submit_key(SUBMIT_KEY)
            .view(t, draft, layer, events(host)),
    }
}

pub(super) fn form_words(locale: Locale) -> FormWords {
    FormWords {
        submit: W::Submit.text(locale).to_owned(),
        required: W::Required.text(locale).to_owned(),
        not_a_number: W::NotANumber.text(locale).to_owned(),
    }
}

fn events<S: 'static>(host: ArtifactHost<S>) -> FormEvents<S> {
    let ArtifactHost { draft, send } = host;
    FormEvents {
        access: draft,
        submit: Rc::new(move |state: &mut S, _| send(state, ArtifactIntent::Submit)),
        change: None,
    }
}

#[must_use]
pub fn submission(view: &ArtifactView, draft: &mut FormDraft) -> Option<FormSubmission> {
    let ArtifactBody::Form { fields, .. } = &view.body else {
        return None;
    };
    if draft.submitting() {
        return None;
    }
    let specs: Vec<form::FormField> = fields.iter().map(field).collect();
    let values = draft.validate(&specs, &form_words(view.locale))?;
    Some(FormSubmission {
        artifact_id: ArtifactId::new(view.id.clone()),
        version: view.version,
        values: values
            .into_iter()
            .map(|(key, value)| FormValue {
                key,
                value: cell(value),
            })
            .collect(),
    })
}

// Why: a cell as the table shows it: a figure in the table's number form,
// a yes or no for a flag, nothing for an empty cell.
fn words(locale: Locale, cell: &Cell) -> String {
    match cell {
        Cell::Text(words) => words.clone(),
        Cell::Number(n) => table::figure(*n),
        Cell::Bool(true) => W::Yes.text(locale).to_owned(),
        Cell::Bool(false) => W::No.text(locale).to_owned(),
        Cell::Empty => String::new(),
    }
}

pub(super) fn cell(value: FieldValue) -> Cell {
    match value {
        FieldValue::Text(words) => Cell::Text(words),
        FieldValue::Number(n) => Cell::Number(n),
        FieldValue::Bool(b) => Cell::Bool(b),
        FieldValue::Empty => Cell::Empty,
    }
}

fn column(c: &TableColumn) -> table::TableColumn {
    table::TableColumn::new(c.key.clone(), c.label.clone(), c.numeric)
}

fn item(i: &ListItem) -> DataItem {
    DataItem {
        title: i.title.clone(),
        detail: i.detail.clone(),
        done: i.done,
    }
}

const fn chart_kind(kind: ChartKind) -> chart::ChartKind {
    match kind {
        ChartKind::Bar => chart::ChartKind::Bar,
        ChartKind::Line => chart::ChartKind::Line,
        ChartKind::Pie => chart::ChartKind::Pie,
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

pub(super) fn field(f: &FormField) -> form::FormField {
    form::FormField {
        key: f.key.clone(),
        label: f.label.clone(),
        kind: match &f.kind {
            FieldKind::Text => form::FieldKind::Text,
            FieldKind::Multiline => form::FieldKind::Multiline,
            FieldKind::Number => form::FieldKind::Number,
            FieldKind::Select { options } => form::FieldKind::Select {
                options: options.clone(),
            },
            FieldKind::Checkbox => form::FieldKind::Checkbox,
        },
        required: f.required,
        placeholder: f.placeholder.clone(),
    }
}
