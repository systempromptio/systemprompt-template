//! What the Brain destination asks of the service and what it hears back.

use systemprompt_device_members::brain::{BrainFeed, GraphQuery};
use systemprompt_harness::client::screen::brain::{BrainFailure, FactFilter};
use systemprompt_identifiers::{BrainDisputeId, BrainFactId, BrainProposalId, BrainRecallId};
use systemprompt_models::brain::client::{FactWhy, ResolveRequest};
use systemprompt_models::brain::views::{
    BrainGraph, BrainOverview, DisputePage, FactView, FactViewPage, KindView, RecallDetail,
    RecallPage, SearchResults, TopicView,
};
use systemprompt_models::brain::{
    BrainProposal, EnteredFact, FactRevision, ProposalReplayReport, SubjectKey,
};
use systemprompt_ui_views::brain::{DisputeReason, FactAction};

#[derive(Debug, Clone)]
pub enum BrainEffect {
    Facts {
        generation: u64,
        filter: FactFilter,
        after: Option<String>,
    },
    Search {
        generation: u64,
        query: String,
        filter: FactFilter,
    },
    Proposals,
    Fact(BrainFactId),
    Decide {
        id: BrainProposalId,
        approve: bool,
    },
    Act {
        id: BrainFactId,
        action: FactAction,
    },
    Why(BrainFactId),
    Enter(Box<EnteredFact>),
    Overview,
    Kinds,
    Topics,
    Recalls {
        generation: u64,
        mine: bool,
        after: Option<String>,
    },
    Recall(BrainRecallId),
    Graph {
        generation: u64,
        query: Box<GraphQuery>,
    },
    Subject(SubjectKey),
    Disputes,
    Resolve {
        id: BrainDisputeId,
        request: Box<ResolveRequest>,
    },
    Replay(BrainProposalId),
    Edit {
        id: BrainFactId,
        // JSON: a fact's fields are its kind's free-form field map.
        fields: Box<serde_json::Map<String, serde_json::Value>>,
    },
}

#[derive(Debug, Clone)]
pub enum BrainEvent {
    Feed(BrainFeed),
    Facts {
        generation: u64,
        result: Result<FactViewPage, BrainFailure>,
    },
    Searched {
        generation: u64,
        result: Result<SearchResults, BrainFailure>,
    },
    Proposals(Result<Vec<BrainProposal>, BrainFailure>),
    Fact {
        id: BrainFactId,
        fact: Box<Result<FactView, BrainFailure>>,
        timeline: Result<Vec<FactRevision>, BrainFailure>,
    },
    Decided {
        id: BrainProposalId,
        result: Result<(), BrainFailure>,
    },
    Acted {
        id: BrainFactId,
        action: FactAction,
        result: Result<(), BrainFailure>,
    },
    Disputed {
        id: BrainFactId,
        reason: DisputeReason,
        result: Result<BrainDisputeId, BrainFailure>,
    },
    Why {
        id: BrainFactId,
        result: Box<Result<FactWhy, BrainFailure>>,
    },
    Entered(Result<(), BrainFailure>),
    Overview(Box<Result<BrainOverview, BrainFailure>>),
    Kinds(Result<Vec<KindView>, BrainFailure>),
    Topics(Result<Vec<TopicView>, BrainFailure>),
    Recalls {
        generation: u64,
        appending: bool,
        result: Result<RecallPage, BrainFailure>,
    },
    Recall {
        id: BrainRecallId,
        result: Box<Result<RecallDetail, BrainFailure>>,
    },
    Graph {
        generation: u64,
        result: Box<Result<BrainGraph, BrainFailure>>,
    },
    Subject {
        subject: SubjectKey,
        result: Result<FactViewPage, BrainFailure>,
    },
    Disputes(Result<DisputePage, BrainFailure>),
    Resolved {
        id: BrainDisputeId,
        result: Result<(), BrainFailure>,
    },
    Replayed {
        id: BrainProposalId,
        result: Box<Result<ProposalReplayReport, BrainFailure>>,
    },
    Edited {
        id: BrainFactId,
        result: Result<(), BrainFailure>,
    },
}
