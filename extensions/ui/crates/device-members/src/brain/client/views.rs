//! Reading the brain's views: the overview, the declared kinds and topics,
//! ranked search, recall receipts, the subject graph and disputes.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use reqwest::Method;
use systemprompt_device::protocol::paths;
use systemprompt_identifiers::BrainRecallId;
use systemprompt_models::brain::views::{
    BrainGraph, BrainOverview, DisputePage, KindView, RecallDetail, RecallPage, SearchResults,
    TopicView,
};

use super::BrainClient;
use super::view_query::{DisputeQuery, GraphQuery, RecallsQuery, SearchQuery};
use crate::members::brain::error::BrainError;
use crate::members::brain::http::Call;

const OVERVIEW: &str = "GET /api/v1/brain/overview";
const KINDS: &str = "GET /api/v1/brain/kinds";
const TOPICS: &str = "GET /api/v1/brain/topics";
const SEARCH: &str = "GET /api/v1/brain/search";
const RECALLS: &str = "GET /api/v1/brain/recalls";
const RECALL: &str = "GET /api/v1/brain/recalls/{id}";
const GRAPH: &str = "GET /api/v1/brain/graph";
const DISPUTES: &str = "GET /api/v1/brain/disputes";

const LIST_BODY: usize = 8 * 1024 * 1024;

impl BrainClient {
    pub async fn overview(&self) -> Result<BrainOverview, BrainError> {
        let url = self.url(paths::BRAIN_OVERVIEW, &[])?;
        let call = Call::new(Method::GET, url, OVERVIEW).limit(LIST_BODY);
        self.json(call, 200).await
    }

    pub async fn kinds(&self) -> Result<Vec<KindView>, BrainError> {
        let url = self.url(paths::BRAIN_KINDS, &[])?;
        let call = Call::new(Method::GET, url, KINDS).limit(LIST_BODY);
        self.json(call, 200).await
    }

    pub async fn topics(&self) -> Result<Vec<TopicView>, BrainError> {
        let url = self.url(paths::BRAIN_TOPICS, &[])?;
        let call = Call::new(Method::GET, url, TOPICS).limit(LIST_BODY);
        self.json(call, 200).await
    }

    pub async fn search(&self, query: &SearchQuery) -> Result<SearchResults, BrainError> {
        let mut url = self.url(paths::BRAIN_SEARCH, &[])?;
        query.encode(&mut url);
        let call = Call::new(Method::GET, url, SEARCH).limit(LIST_BODY);
        self.json(call, 200).await
    }

    pub async fn recalls(&self, query: &RecallsQuery) -> Result<RecallPage, BrainError> {
        let mut url = self.url(paths::BRAIN_RECALLS, &[])?;
        query.encode(&mut url);
        let call = Call::new(Method::GET, url, RECALLS).limit(LIST_BODY);
        self.json(call, 200).await
    }

    pub async fn recall(&self, id: &BrainRecallId) -> Result<RecallDetail, BrainError> {
        let url = self.url(paths::BRAIN_RECALLS, &[id.as_str()])?;
        let call = Call::new(Method::GET, url, RECALL).limit(LIST_BODY);
        self.json(call, 200).await
    }

    pub async fn graph(&self, query: &GraphQuery) -> Result<BrainGraph, BrainError> {
        let mut url = self.url(paths::BRAIN_GRAPH, &[])?;
        query.encode(&mut url);
        let call = Call::new(Method::GET, url, GRAPH).limit(LIST_BODY);
        self.json(call, 200).await
    }

    pub async fn disputes(&self, query: &DisputeQuery) -> Result<DisputePage, BrainError> {
        let mut url = self.url(paths::BRAIN_DISPUTES, &[])?;
        query.encode(&mut url);
        let call = Call::new(Method::GET, url, DISPUTES).limit(LIST_BODY);
        self.json(call, 200).await
    }
}
