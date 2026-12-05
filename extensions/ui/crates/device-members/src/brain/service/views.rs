//! The brain's read views from the shell: the overview, the declared kinds
//! and topics, ranked search, recall receipts, the subject graph and
//! disputes. Each goes through [`BrainService::call`] and changes nothing.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt_identifiers::BrainRecallId;
use systemprompt_models::brain::views::{
    BrainGraph, BrainOverview, DisputePage, KindView, RecallDetail, RecallPage, SearchResults,
    TopicView,
};

use super::{BrainService, Change};
use crate::members::brain::client::{DisputeQuery, GraphQuery, RecallsQuery, SearchQuery};
use crate::members::brain::error::BrainError;

impl BrainService {
    pub async fn overview(&self) -> Result<BrainOverview, BrainError> {
        self.call(
            Change::Nothing,
            |client| async move { client.overview().await },
        )
        .await
    }

    pub async fn kinds(&self) -> Result<Vec<KindView>, BrainError> {
        self.call(
            Change::Nothing,
            |client| async move { client.kinds().await },
        )
        .await
    }

    pub async fn topics(&self) -> Result<Vec<TopicView>, BrainError> {
        self.call(
            Change::Nothing,
            |client| async move { client.topics().await },
        )
        .await
    }

    pub async fn search(&self, query: &SearchQuery) -> Result<SearchResults, BrainError> {
        self.call(Change::Nothing, |client| async move {
            client.search(query).await
        })
        .await
    }

    pub async fn recalls(&self, query: &RecallsQuery) -> Result<RecallPage, BrainError> {
        self.call(Change::Nothing, |client| async move {
            client.recalls(query).await
        })
        .await
    }

    pub async fn recall(&self, id: &BrainRecallId) -> Result<RecallDetail, BrainError> {
        self.call(
            Change::Nothing,
            |client| async move { client.recall(id).await },
        )
        .await
    }

    pub async fn graph(&self, query: &GraphQuery) -> Result<BrainGraph, BrainError> {
        self.call(Change::Nothing, |client| async move {
            client.graph(query).await
        })
        .await
    }

    pub async fn disputes(&self, query: &DisputeQuery) -> Result<DisputePage, BrainError> {
        self.call(Change::Nothing, |client| async move {
            client.disputes(query).await
        })
        .await
    }
}
