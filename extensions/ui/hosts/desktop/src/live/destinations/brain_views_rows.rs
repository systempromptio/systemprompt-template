//! Core's Brain read views reduced to what the page draws.

use std::collections::BTreeMap;

use chrono::{DateTime, Local, Utc};
use systemprompt_models::brain::views::{
    BrainGraph, BrainOverview as CoreOverview, DisputeView, KindView, RecallDetail,
    RecallFactOutcome, RecallSummary, TopicView,
};
use systemprompt_models::brain::{FieldType, ProposalReplayReport};
use systemprompt_ui_views::brain::{
    BrainOverview, Dispute, FactFieldKind, KindField, KindHealth, KindInfo, Recall, RecallDay,
    RecallFact, RecallOpen, RecallOutcome, ReplaySummary, SubjectGraph, SubjectLink, SubjectNode,
    TopicInfo, WithheldCount,
};

use super::brain::row;
use super::brain_review::withheld;
use super::brain_rows::when;

const SESSION_SHOWN: usize = 8;
const NO_SESSION: &str = "-";

#[must_use]
pub(super) fn title(id: &str) -> String {
    let spaced = id.replace(['_', '-'], " ");
    let mut chars = spaced.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

const fn field_kind(kind: FieldType) -> FactFieldKind {
    match kind {
        FieldType::Text => FactFieldKind::Text,
        FieldType::Entity => FactFieldKind::Entity,
        FieldType::Date => FactFieldKind::Date,
        FieldType::Number => FactFieldKind::Number,
        FieldType::Bool => FactFieldKind::Bool,
        FieldType::Enum => FactFieldKind::Choice,
    }
}

const ARTICLES: [&str; 3] = ["A ", "An ", "The "];

#[must_use]
pub(super) fn kind_name(kind: &KindView) -> String {
    let Some(said) = kind
        .description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
    else {
        return title(kind.kind.as_str());
    };
    let bare = ARTICLES
        .iter()
        .find_map(|a| said.strip_prefix(a))
        .unwrap_or(said)
        .trim_end_matches('.');
    title(bare)
}

#[must_use]
pub(super) fn kind_name_of(kinds: Option<&[KindView]>, id: &str) -> String {
    kinds
        .and_then(|all| all.iter().find(|k| k.kind.as_str() == id))
        .map_or_else(|| title(id), kind_name)
}

#[must_use]
pub(super) fn kind_info(kind: &KindView) -> KindInfo {
    KindInfo {
        id: kind.kind.as_str().to_owned(),
        name: kind_name(kind),
        subject: kind.subject.clone(),
        fields: kind
            .fields
            .iter()
            .map(|f| KindField {
                name: f.name.clone(),
                label: title(&f.name),
                kind: field_kind(f.field_type),
                required: f.required,
                fixed: f.field_type == FieldType::Entity,
            })
            .collect(),
    }
}

#[must_use]
pub(super) fn topic_info(topic: &TopicView) -> TopicInfo {
    TopicInfo {
        id: topic.id.as_str().to_owned(),
        name: topic.name.clone(),
    }
}

fn whole(n: i64) -> u64 {
    // Why: discard-ok: a negative count shows as zero.
    u64::try_from(n).unwrap_or_default()
}

#[must_use]
pub(super) fn overview(
    view: &CoreOverview,
    awaiting: usize,
    kinds: Option<&[KindView]>,
) -> BrainOverview {
    BrainOverview {
        live: whole(view.totals.live()),
        recalled: whole(view.injected_30d),
        recalls: whole(view.recalls_30d),
        awaiting: u64::try_from(awaiting).unwrap_or(u64::MAX),
        disputed: whole(view.open_disputes),
        kinds: view
            .kinds
            .iter()
            .map(|k| KindHealth {
                kind: k.kind.as_str().to_owned(),
                name: kind_name_of(kinds, k.kind.as_str()),
                facts: whole(k.live),
                recalled: whole(k.injected),
                cited: k.cited_rate,
                corrected: k.corrected_rate,
                review_due: whole(k.review_due),
                disputes: whole(k.open_disputes),
            })
            .collect(),
    }
}

fn session(recall: &RecallSummary) -> String {
    recall
        .session_id
        .as_ref()
        .map(ToString::to_string)
        .or_else(|| {
            recall
                .gateway_conversation_id
                .as_ref()
                .map(ToString::to_string)
        })
        .map_or_else(
            || NO_SESSION.to_owned(),
            |id| id.chars().take(SESSION_SHOWN).collect(),
        )
}

#[must_use]
pub(super) fn recall_days(recalls: &[RecallSummary], now: DateTime<Utc>) -> Vec<RecallDay> {
    let today = now.with_timezone(&Local).date_naive();
    let mut days: BTreeMap<std::cmp::Reverse<chrono::NaiveDate>, Vec<Recall>> = BTreeMap::new();
    for recall in recalls {
        let day = recall.at.with_timezone(&Local).date_naive();
        days.entry(std::cmp::Reverse(day))
            .or_default()
            .push(Recall {
                id: row(recall.id.as_str()),
                when: when(recall.at, now),
                client: recall.client.clone(),
                session: session(recall),
                project: recall
                    .project
                    .clone()
                    .or_else(|| recall.workflow.as_ref().map(ToString::to_string)),
                given: recall.injected_count,
                held: recall.withheld_count,
            });
    }
    days.into_iter()
        .map(|(std::cmp::Reverse(day), recalls)| RecallDay {
            day: day.format("%Y-%m-%d").to_string(),
            date: day.format("%e %b %Y").to_string().trim().to_owned(),
            days_ago: (today - day).num_days(),
            recalls,
        })
        .collect()
}

#[must_use]
pub(super) fn recall_open(detail: &RecallDetail) -> RecallOpen {
    RecallOpen {
        given: detail
            .injected
            .iter()
            .map(|f| RecallFact {
                id: row(f.fact_id.as_str()),
                statement: f.statement.clone().unwrap_or_default(),
                kind: f
                    .kind
                    .as_ref()
                    .map(|k| k.as_str().to_owned())
                    .unwrap_or_default(),
                outcome: match f.outcome {
                    RecallFactOutcome::Cited => RecallOutcome::Cited,
                    RecallFactOutcome::Corrected => RecallOutcome::Corrected,
                    RecallFactOutcome::None => RecallOutcome::Unused,
                },
            })
            .collect(),
        withheld: detail
            .withheld
            .iter()
            .map(|w| WithheldCount {
                reason: withheld(w.reason),
                count: w.count,
            })
            .collect(),
    }
}

fn subject(kind: &str, id: &str) -> String {
    format!("{kind}:{id}")
}

#[must_use]
pub(super) fn subject_graph(graph: &BrainGraph) -> SubjectGraph {
    SubjectGraph {
        nodes: graph
            .nodes
            .iter()
            .map(|n| SubjectNode {
                id: subject(&n.subject_kind, &n.subject_id),
                label: n
                    .display_name
                    .clone()
                    .unwrap_or_else(|| n.subject_id.clone()),
                facts: n.fact_count,
                kinds: n.kinds.iter().map(|k| k.as_str().to_owned()).collect(),
            })
            .collect(),
        links: graph
            .edges
            .iter()
            .map(|e| SubjectLink {
                from: subject(&e.from.kind, &e.from.id),
                to: subject(&e.to.kind, &e.to.id),
                label: e
                    .via_field
                    .as_deref()
                    .map_or_else(|| title(e.via_kind.as_str()), title),
            })
            .collect(),
        truncated: graph.truncated,
    }
}

#[must_use]
pub(super) fn dispute(view: &DisputeView, now: DateTime<Utc>) -> Dispute {
    Dispute {
        id: row(view.id.as_str()),
        fact: row(view.fact_id.as_str()),
        statement: view.fact_statement.clone(),
        kind: view.fact_kind.as_str().to_owned(),
        reason: view.reason.clone(),
        when: when(view.opened_at, now),
        can_resolve: view.can_govern,
    }
}

#[must_use]
pub(super) const fn replay(report: &ProposalReplayReport) -> ReplaySummary {
    let proposed = &report.proposed;
    ReplaySummary {
        events: proposed.events,
        create: proposed.would_create,
        revise: proposed.would_revise,
        dispute: proposed.would_dispute,
        unchanged: proposed.unchanged,
        failed: proposed.failed,
    }
}
