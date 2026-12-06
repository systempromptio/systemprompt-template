//! The Brain's keys a scripted walk presses or waits for: the fixed controls
//! of each tab and the rows the destination holds, by the keys the views give
//! them.

use systemprompt_ui_views::brain::{BRAIN_GRAPH_KEY, BrainTab, tab_key};

use super::super::LiveApp;

const FIXED: &[&str] = &[
    "brain-tabs",
    "brain-add",
    "brain-add-form",
    "form-subject",
    "form-send",
    "form-cancel",
    "overview-intro",
    "figure-live",
    "figure-recalled",
    "figure-awaiting",
    "figure-disputed",
    "brain-overview-kinds",
    "overview-empty",
    "facts-intro",
    "brain-layout",
    "brain-more",
    "graph-intro",
    "graph-bar",
    "graph-find",
    "graph-depth",
    "graph-layout",
    "brain-graph-zoom-reset",
    "graph-filters",
    "graph-kind-pick",
    "graph-topic-pick",
    "graph-fit",
    "graph-picker",
    "graph-pick-all",
    "taxonomy-intro",
    "taxonomy-kinds",
    "taxonomy-topics",
    "taxonomy-links",
    "fact-summary",
    "fact-history",
    "fact-gone",
    "fact-gone-close",
    "act-more",
    "brain-graph-count",
    "brain-graph-canvas",
    "brain-graph-empty",
    "subject-inspector",
    "subject-close",
    "activity-intro",
    "brain-audience",
    "brain-recalls",
    "brain-recalls-empty",
    "recalls-more",
    "review-intro",
    "brain-review-disputes",
    "brain-review-due",
    "brain-review-proposals",
    "resolve-note",
    "resolve-upheld",
    "resolve-dismissed",
    "resolve-cancel",
    "replay-report",
    "replay-close",
    "act-edit",
    "act-confirm",
    "act-pin",
    "act-dispute",
    "act-remove",
    "dispute-0",
    "dispute-1",
    "dispute-2",
    "dispute-no",
    "dispute-ask",
    "fact-why",
    "why-body",
    "act-erase",
    "erase-yes",
    "erase-no",
    "edit-save",
    "edit-cancel",
];

const TAB_NAMES: [&str; 6] = [
    "overview", "facts", "graph", "taxonomy", "activity", "review",
];

fn tabs(keys: &mut Vec<String>) {
    keys.extend(BrainTab::ALL.iter().map(|tab| tab_key(*tab)));
    keys.extend(TAB_NAMES.iter().map(|name| format!("brain-section-{name}")));
}

fn reads(app: &LiveApp, keys: &mut Vec<String>) {
    let reads = &app.brain.reads;
    for kind in reads.kinds.ready().into_iter().flatten() {
        let id = kind.kind.as_str();
        keys.extend([
            format!("kind-filter-{id}"),
            format!("open-kind-{id}"),
            format!("never-open-{id}"),
            format!("form-kind-{id}"),
            format!("graph-pick-{id}"),
            format!("taxonomy-kind-{id}"),
        ]);
        keys.extend(kind.fields.iter().flat_map(|f| {
            [
                format!("form-field-{}", f.name),
                format!("edit-field-{}", f.name),
            ]
        }));
    }
    for topic in reads.topics.ready().into_iter().flatten() {
        keys.push(format!("topic-filter-{}", topic.id.as_str()));
        keys.push(format!("graph-pick-{}", topic.id.as_str()));
        keys.push(format!("taxonomy-topic-{}", topic.id.as_str()));
    }
    for recall in reads.recalls.ready().into_iter().flatten() {
        keys.push(format!("recall-{}", recall.id.as_str()));
    }
    if let Some((id, _)) = &reads.recall {
        keys.push(format!("recall-open-{}", id.as_str()));
    }
    if let Some(found) = app.brain.searched.as_ref().and_then(|s| s.hits.ready()) {
        keys.extend(found.iter().map(|f| format!("fact-{}", f.id.as_str())));
    }
    if let Some((_, detail)) = &reads.recall {
        for fact in detail.ready().into_iter().flat_map(|d| d.injected.iter()) {
            keys.push(format!("given-{}", fact.fact_id.as_str()));
            keys.push(format!("wrong-{}", fact.fact_id.as_str()));
        }
    }
    for dispute in reads.disputes.ready().into_iter().flatten() {
        keys.push(format!("dispute-{}", dispute.id.as_str()));
        keys.push(format!("resolve-open-{}", dispute.id.as_str()));
    }
    for node in reads.graph.ready().into_iter().flat_map(|g| g.nodes.iter()) {
        keys.push(format!(
            "{BRAIN_GRAPH_KEY}-node-{}:{}",
            node.subject_kind, node.subject_id
        ));
    }
    if let Some(subject) = &reads.subject {
        for fact in subject.facts.ready().into_iter().flatten() {
            keys.push(format!("subject-fact-{}", fact.id.as_str()));
        }
    }
}

#[must_use]
pub fn part_keys(app: &LiveApp) -> Vec<String> {
    let mut keys: Vec<String> = FIXED.iter().map(|k| (*k).to_owned()).collect();
    tabs(&mut keys);
    reads(app, &mut keys);
    keys
}
