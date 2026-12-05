//! Core's records as the working pane's models and back:
//!
//! a stored artifact as the pane's artifact view (every body kind field by
//! field), a submitted form as core's typed form submission, a proposal with
//! the blocks it touches as a proposal card, and the pane's bound subject as
//! the work context the engine binds the session to.

use chrono::{DateTime, Utc};
use systemprompt_device_members::work::model::WorkContext;
use systemprompt_engine::store as stored;
use systemprompt_harness::client::screen::governance::ago;
use systemprompt_identifiers::{ArtifactId, DocumentId};
use systemprompt_models::documents::client::{DriveProposal, DriveProposalDetail};
use systemprompt_models::session::Artifact;
use systemprompt_ui_views::artifact::{
    ArtifactBody, ArtifactView, Cell, ChartKind, FieldKind, FormField, FormSubmission, ListItem,
    Point, Series, TableColumn,
};
use systemprompt_ui_views::drive::{ProposalCard, ProposalLine, ProposalLineKind, ProposalState};
use systemprompt_ui_views::frame::work::WorkSubject;

use super::super::LiveApp;
use super::strings;

// Why: the tag core gives a proposal an agent opened.
const AGENT: &str = "agent";

fn cell(cell: &stored::Cell) -> Cell {
    match cell {
        stored::Cell::Text(text) => Cell::Text(text.clone()),
        stored::Cell::Number(n) => Cell::Number(*n),
        stored::Cell::Bool(b) => Cell::Bool(*b),
        stored::Cell::Empty => Cell::Empty,
    }
}

fn stored_cell(cell: &Cell) -> stored::Cell {
    match cell {
        Cell::Text(text) => stored::Cell::Text(text.clone()),
        Cell::Number(n) => stored::Cell::Number(*n),
        Cell::Bool(b) => stored::Cell::Bool(*b),
        Cell::Empty => stored::Cell::Empty,
    }
}

// Why: the values as the form typed them, which the engine stores on the
// user message as a part of their own.
#[must_use]
pub fn form_submission(submission: &FormSubmission) -> stored::FormSubmission {
    stored::FormSubmission {
        artifact_id: submission.artifact_id.clone(),
        version: submission.version,
        values: submission
            .values
            .iter()
            .map(|v| stored::FormValue {
                key: v.key.clone(),
                value: stored_cell(&v.value),
            })
            .collect(),
    }
}

const fn chart(kind: stored::ChartKind) -> ChartKind {
    match kind {
        stored::ChartKind::Bar => ChartKind::Bar,
        stored::ChartKind::Line => ChartKind::Line,
        stored::ChartKind::Pie => ChartKind::Pie,
    }
}

fn field_kind(kind: &stored::FieldKind) -> FieldKind {
    match kind {
        stored::FieldKind::Text => FieldKind::Text,
        stored::FieldKind::Multiline => FieldKind::Multiline,
        stored::FieldKind::Number => FieldKind::Number,
        stored::FieldKind::Select { options } => FieldKind::Select {
            options: options.clone(),
        },
        stored::FieldKind::Checkbox => FieldKind::Checkbox,
    }
}

fn field(field: &stored::FormField) -> FormField {
    FormField {
        key: field.key.clone(),
        label: field.label.clone(),
        kind: field_kind(&field.kind),
        required: field.required,
        placeholder: field.placeholder.clone(),
    }
}

fn body(body: &stored::ArtifactBody) -> ArtifactBody {
    match body {
        stored::ArtifactBody::Text { markdown } => ArtifactBody::Text {
            markdown: markdown.clone(),
        },
        stored::ArtifactBody::Table { columns, rows } => ArtifactBody::Table {
            columns: columns
                .iter()
                .map(|c| TableColumn {
                    key: c.key.clone(),
                    label: c.label.clone(),
                    numeric: c.numeric,
                })
                .collect(),
            rows: rows
                .iter()
                .map(|row| row.iter().map(cell).collect())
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
            series,
        } => ArtifactBody::Chart {
            kind: chart(*kind),
            x_label: x_label.clone(),
            y_label: y_label.clone(),
            series: series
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
                .collect(),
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
pub fn artifact_view(artifact: &Artifact) -> ArtifactView {
    ArtifactView {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        id: artifact.id.as_str().to_owned(),
        title: artifact.title.clone(),
        version: artifact.version,
        body: body(&artifact.body),
    }
}

#[must_use]
pub fn opened(raw: &str, now: DateTime<Utc>) -> String {
    DateTime::parse_from_rfc3339(raw).map_or_else(
        |_| raw.to_owned(),
        |at| strings::ago(ago(at.with_timezone(&Utc), now)),
    )
}

fn block(text: Option<&String>, kind: ProposalLineKind) -> impl Iterator<Item = ProposalLine> + '_ {
    text.into_iter()
        .flat_map(|text| text.split('\n'))
        .map(move |line| ProposalLine {
            kind,
            text: line.to_owned(),
        })
}

// Why: a card with no lines, for a proposal whose blocks could not be read.
#[must_use]
pub fn card(proposal: &DriveProposal, now: DateTime<Utc>) -> ProposalCard {
    ProposalCard {
        id: proposal.id.clone(),
        author: proposal.proposer.clone(),
        agent: proposal.actor_kind == AGENT,
        message: proposal.message.clone(),
        opened: opened(&proposal.created_at, now),
        state: ProposalState::Open,
        lines: Vec::new(),
    }
}

// Why: each touched block's text before as deleted lines and after as
// inserted lines, as core's review draws a proposal.
#[must_use]
pub fn detailed_card(detail: &DriveProposalDetail, now: DateTime<Utc>) -> ProposalCard {
    let lines = detail
        .changes
        .iter()
        .flat_map(|change| {
            block(change.before.as_ref(), ProposalLineKind::Delete)
                .chain(block(change.after.as_ref(), ProposalLineKind::Insert))
        })
        .collect();
    ProposalCard {
        lines,
        ..card(&detail.proposal, now)
    }
}

// Why: the context the engine binds a session to; a document names the
// revision its preview shows once that has been read, and a section's list
// binds the section as a whole.
#[must_use]
pub fn context(subject: &WorkSubject, app: &LiveApp) -> Option<WorkContext> {
    match subject {
        WorkSubject::Document { id, title } | WorkSubject::DocumentSide { id, title } => {
            let id = DocumentId::try_new(id.clone()).ok()?;
            let revision = app
                .drive
                .open
                .as_ref()
                .filter(|open| open.id == id)
                .and_then(|open| open.read.as_ref())
                .and_then(|read| read.detail.as_ref().ok())
                .map(|detail| detail.head.id.clone());
            Some(WorkContext::Document {
                id,
                title: title.clone(),
                revision,
            })
        },
        WorkSubject::Artifact { id, title } => Some(WorkContext::Artifact {
            id: ArtifactId::new(id.clone()),
            title: title.clone(),
        }),
        WorkSubject::Fact { id, title } => Some(WorkContext::Fact {
            id: id.clone(),
            title: title.clone(),
        }),
        WorkSubject::Decision { id, title } => Some(WorkContext::Decision {
            id: id.clone(),
            title: title.clone(),
        }),
        WorkSubject::Notice { id, title } => Some(WorkContext::Notice {
            id: id.clone(),
            title: title.clone(),
        }),
        WorkSubject::Destination(view) => Some(WorkContext::Section {
            key: super::id_of(*view).to_owned(),
            title: view.name_in(app.work.pane.locale).to_owned(),
        }),
        WorkSubject::Change { .. }
        | WorkSubject::Conversation { .. }
        | WorkSubject::SessionDetails { .. } => None,
    }
}
