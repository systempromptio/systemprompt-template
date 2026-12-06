//! The Brain's tab intents: kinds, topics, recalls, disputes and proposal
//! replays.

use systemprompt_device_members::brain::BrainFeed;
use systemprompt_harness::client::screen::brain::{FactListing, Load, ProposalInbox};
use systemprompt_identifiers::{BrainDisputeId, BrainRecallId};
use systemprompt_models::brain::WithheldReason;
use systemprompt_models::brain::client::{DisputeOutcome, FactWhy, ResolveRequest};
use systemprompt_ui_views::brain::{
    BrainIntent, BrainLayout, BrainTab, FieldsForm, GraphPanel, RecallAudience, Resolution,
    Resolving, WhyBody, Withheld,
};
use systemprompt_ui_views::components::graph::GraphState;
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::brain::{BrainEffect, BrainReads, BrainState};
use super::brain_views::{read_recalls, read_tab};

pub(super) const fn withheld(reason: WithheldReason) -> Withheld {
    match reason {
        WithheldReason::Scope => Withheld::Scope,
        WithheldReason::Source => Withheld::Source,
        WithheldReason::AgentCapped => Withheld::AgentCapped,
        WithheldReason::Stale => Withheld::Stale,
        WithheldReason::ReviewDue => Withheld::ReviewDue,
        WithheldReason::Disputed => Withheld::Disputed,
        WithheldReason::Quota => Withheld::Quota,
        WithheldReason::MaxFacts => Withheld::MaxFacts,
        WithheldReason::Budget => Withheld::Budget,
        WithheldReason::LowScore => Withheld::LowScore,
        WithheldReason::ContextCap => Withheld::ContextCap,
        WithheldReason::UnknownName => Withheld::UnknownName,
        WithheldReason::NoSignal => Withheld::NoSignal,
        WithheldReason::Unavailable => Withheld::Unavailable,
    }
}

pub(super) fn why_body(why: &FactWhy) -> WhyBody {
    let terms = &why.terms;
    WhyBody {
        withheld: why.withheld.map(withheld),
        terms: [
            terms.base,
            terms.subject,
            terms.workflow,
            terms.recency,
            terms.usage,
            terms.total,
        ],
    }
}

fn open_recall(app: &mut LiveApp, at: RowRef) {
    let Ok(id) = BrainRecallId::try_new(at.0) else {
        return;
    };
    if app
        .brain
        .reads
        .recall
        .as_ref()
        .is_some_and(|(held, _)| *held == id)
    {
        app.brain.reads.recall = None;
        return;
    }
    app.brain.reads.recall = Some((id.clone(), Load::Loading));
    app.push(Effect::Brain(BrainEffect::Recall(id)));
}

fn resolve(app: &mut LiveApp, outcome: Resolution) {
    let Some(resolving) = app.brain.resolving.as_mut().filter(|r| r.sending.is_none()) else {
        return;
    };
    let Ok(id) = BrainDisputeId::try_new(resolving.id.0.clone()) else {
        return;
    };
    let Some(fact_id) = app
        .brain
        .reads
        .disputes
        .ready()
        .and_then(|all| all.iter().find(|d| d.id == id))
        .map(|d| d.fact_id.clone())
    else {
        return;
    };
    let note = resolving.note.text.trim().to_owned();
    resolving.sending = Some(outcome);
    resolving.refused = None;
    let request = ResolveRequest {
        fact_id,
        outcome: match outcome {
            Resolution::Upheld => DisputeOutcome::Upheld,
            Resolution::Dismissed => DisputeOutcome::Dismissed,
        },
        note: (!note.is_empty()).then_some(note),
    };
    app.push(Effect::Brain(BrainEffect::Resolve {
        id,
        request: Box::new(request),
    }));
}

fn replay(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = app.brain.proposal_id(at) else {
        return;
    };
    app.brain.reads.replay = Some((id.clone(), Load::Loading));
    app.push(Effect::Brain(BrainEffect::Replay(id)));
}

pub(super) fn intent(app: &mut LiveApp, intent: BrainIntent) {
    match intent {
        BrainIntent::Tab(tab) => {
            app.brain.tab = tab;
            read_tab(app);
        },
        BrainIntent::Kinds(pick) => app.brain.kinds = pick,
        BrainIntent::OpenKind(kind) => {
            app.brain.kinds = Pick::Some(vec![kind.0]);
            app.brain.tab = BrainTab::Facts;
        },
        BrainIntent::Topic(topic) => {
            app.brain.topic = if app.brain.topic.as_deref() == Some(topic.0.as_str()) {
                None
            } else {
                Some(topic.0)
            };
        },
        BrainIntent::Audience(audience) => {
            app.brain.audience = audience;
            read_recalls(app, None);
        },
        BrainIntent::OpenRecall(at) => open_recall(app, at),
        BrainIntent::MoreRecalls => {
            if let Some(after) = app.brain.reads.recalls_next.clone() {
                read_recalls(app, Some(after));
            }
        },
        BrainIntent::AskResolve(at) => {
            app.brain.resolving = Some(Resolving {
                id: at,
                ..Resolving::default()
            });
        },
        BrainIntent::Resolve(outcome) => resolve(app, outcome),
        BrainIntent::CancelResolve => app.brain.resolving = None,
        BrainIntent::Replay(at) => replay(app, &at),
        BrainIntent::CloseReplay => app.brain.reads.replay = None,
        _ => {},
    }
}

impl Default for BrainState {
    fn default() -> Self {
        Self {
            feed: BrainFeed::default(),
            listing: FactListing::default(),
            inbox: ProposalInbox::default(),
            detail: None,
            search: TextEdit::default(),
            searched: None,
            decided: None,
            invalid_search: None,
            layout: BrainLayout::default(),
            graph: GraphState::default(),
            panel: GraphPanel::default(),
            find: TextEdit::default(),
            acting: None,
            refused: None,
            removing: None,
            erasing: None,
            editing: None,
            edit_form: FieldsForm::default(),
            tab: BrainTab::default(),
            kinds: Pick::All,
            topic: None,
            disputing: None,
            why: Load::Idle,
            form: None,
            audience: RecallAudience::default(),
            resolving: None,
            reads: BrainReads::default(),
            me: None,
            governs: std::collections::BTreeMap::new(),
            knowledge: None,
            people: std::collections::BTreeMap::new(),
        }
    }
}
