//! The Brain's review count, recall history source, never-recalled kinds and tab intents.

use chrono::{DateTime, Utc};
use systemprompt_harness::client::screen::brain::ProposalInbox;
use systemprompt_models::brain::client::FactWhy;
use systemprompt_models::brain::{FactStatus, WithheldReason};
use systemprompt_ui_views::brain::{
    BLOAT_ANALYSIS, BrainIntent, CoreRead, RecallDay, WhyBody, Withheld,
};
use systemprompt_ui_views::components::multiselect::Pick;

use super::super::LiveApp;
use super::brain::BrainState;
use systemprompt_harness::client::screen::brain::{FactListing, Load};
use systemprompt_harness::members::brain::BrainFeed;
use systemprompt_ui_views::brain::{BrainLayout, BrainTab, RecallAudience};
use systemprompt_ui_views::components::graph::GraphState;
use systemprompt_ui_views::components::theme::rune::TextEdit;

const KIND_FIELD: &str = "kind";
const KIND_WORD: &str = "Kind ";

#[must_use]
pub const fn recalls(_: &BrainState) -> CoreRead<Vec<RecallDay>> {
    CoreRead::NotAvailable
}

pub(super) fn never_recalled(inbox: &ProposalInbox) -> Vec<String> {
    inbox
        .open()
        .filter(|p| p.analysis == BLOAT_ANALYSIS)
        .filter_map(|p| {
            p.body
                .get(KIND_FIELD)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
                .or_else(|| {
                    p.summary
                        .strip_prefix(KIND_WORD)
                        .and_then(|rest| rest.split_whitespace().next())
                        .map(str::to_owned)
                })
        })
        .collect()
}

impl BrainState {
    #[must_use]
    pub fn review_count(&self, now: DateTime<Utc>) -> usize {
        let due = self
            .listing
            .facts
            .ready()
            .into_iter()
            .flatten()
            .filter(|f| {
                !f.status.is_terminal() && (f.status == FactStatus::Stale || f.is_review_due(now))
            })
            .count();
        let proposals = self
            .inbox
            .open()
            .filter(|p| p.analysis != BLOAT_ANALYSIS)
            .count();
        self.opened.len() + due + proposals
    }
}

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

pub(super) fn intent(app: &mut LiveApp, intent: BrainIntent) {
    match intent {
        BrainIntent::Tab(tab) => app.brain.tab = tab,
        BrainIntent::Kinds(pick) => app.brain.kinds = pick,
        BrainIntent::OpenKind(kind) => {
            app.brain.kinds = Pick::Some(vec![kind.0]);
            app.brain.tab = BrainTab::Facts;
        },
        BrainIntent::Audience(audience) => app.brain.audience = audience,
        BrainIntent::OpenRecall(at) => {
            app.brain.open_recall = if app.brain.open_recall.as_ref() == Some(&at) {
                None
            } else {
                Some(at)
            };
        },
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
            decided: None,
            invalid_search: None,
            layout: BrainLayout::default(),
            graph: GraphState::default(),
            acting: None,
            refused: None,
            removing: None,
            tab: BrainTab::default(),
            kinds: Pick::All,
            disputing: None,
            why: Load::Idle,
            opened: Vec::new(),
            form: None,
            audience: RecallAudience::default(),
            open_recall: None,
        }
    }
}
