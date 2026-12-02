//! An artifact's body as the component for its kind: the agent's Markdown,
//! a data table, a list, a chart or a form, mapped from the pane's model.

use std::rc::Rc;

use systemprompt_ui_components::chart::{self, Chart, ChartPoint, ChartSeries};
use systemprompt_ui_components::data_list::{DataItem, DataList};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::form::{
    self, FieldValue, FormDraft, FormEvents, FormView, FormWords,
};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::table::{self, DataTable};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::model::{
    ArtifactBody, ArtifactView, Cell, ChartKind, FieldKind, FormField, FormSubmission, FormValue,
    ListItem, Series, TableColumn,
};
use super::{ArtifactHost, ArtifactIntent, SUBMIT_KEY, body_key, strings};

pub(super) fn body<S: 'static>(
    t: &Tokens,
    view: &ArtifactView,
    draft: &FormDraft,
    layer: &mut Vec<El>,
    host: ArtifactHost<S>,
) -> El {
    let key = body_key(view.body.kind());
    let title = view.title.clone();
    match &view.body {
        ArtifactBody::Text { markdown } if markdown.trim().is_empty() => {
            EmptyState::new(key, strings::EMPTY_TEXT).build(t)
        },
        ArtifactBody::Text { markdown } => Markdown::new(key, markdown.clone())
            .label(title)
            .selectable(true)
            .view(t, |_: &mut S, _| {}),
        ArtifactBody::Table { columns, rows } => DataTable::new(key, title)
            .columns(columns.iter().map(column).collect())
            .rows(rows.iter().map(|r| r.iter().map(words).collect()).collect())
            .caption(strings::rows(rows.len()))
            .empty(strings::EMPTY_TABLE)
            .build(t),
        ArtifactBody::List { items } => DataList::new(key, title)
            .items(items.iter().map(item).collect())
            .marks(strings::DONE, strings::NOT_DONE)
            .empty(strings::EMPTY_LIST)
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
            .empty(strings::EMPTY_CHART)
            .build(t),
        ArtifactBody::Form {
            fields,
            submit_label,
        } => {
            let words = form_words();
            FormView::new(key, title, words)
                .fields(fields.iter().map(field).collect())
                .submit_label(submit_label.clone())
                .submit_key(SUBMIT_KEY)
                .view(t, draft, layer, events(view, host))
        },
    }
}

// Why: the words a form shows that are not the agent's, for the form and
// for a submit by key, which checks the fields as the button does.
pub(super) fn form_words() -> FormWords {
    FormWords {
        submit: strings::SUBMIT.to_owned(),
        required: strings::REQUIRED.to_owned(),
        not_a_number: strings::NOT_A_NUMBER.to_owned(),
    }
}

fn events<S: 'static>(view: &ArtifactView, host: ArtifactHost<S>) -> FormEvents<S> {
    let ArtifactHost { draft, send } = host;
    let (id, version) = (view.id.clone(), view.version);
    FormEvents {
        access: draft,
        submit: Rc::new(move |state: &mut S, values: Vec<(String, FieldValue)>| {
            let submission = FormSubmission {
                artifact_id: id.clone(),
                version,
                values: values
                    .into_iter()
                    .map(|(key, value)| FormValue {
                        key,
                        value: cell(value),
                    })
                    .collect(),
            };
            send(state, ArtifactIntent::Submit(submission));
        }),
        change: Some(Rc::new(
            move |state: &mut S, key: &str, value: FieldValue| {
                send(
                    state,
                    ArtifactIntent::EditField {
                        key: key.to_owned(),
                        value: cell(value),
                    },
                );
            },
        )),
    }
}

// Why: a cell as the table shows it: a figure in the table's number form,
// a yes or no for a flag, nothing for an empty cell.
fn words(cell: &Cell) -> String {
    match cell {
        Cell::Text(words) => words.clone(),
        Cell::Number(n) => table::figure(*n),
        Cell::Bool(true) => strings::YES.to_owned(),
        Cell::Bool(false) => strings::NO.to_owned(),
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
