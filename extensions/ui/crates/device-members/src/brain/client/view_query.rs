//! The filters of the read views (search, recalls, the subject graph and
//! disputes), encoded as the instance's query parameters. Every filter left
//! out is not sent.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::identifiers::{FactKindId, TopicId};
use systemprompt::models::brain::views::DisputeState;
use systemprompt::models::brain::{FactStatus, SubjectKey};
use url::Url;

use super::query::strip_empty_query;

/// A ranked text search: the words (never empty), a kind, any of several
/// statuses, a size (1 to 100; the instance's default is 20) and the
/// project whose facts are visible.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchQuery {
    pub q: String,
    pub kind: Option<FactKindId>,
    pub statuses: Vec<FactStatus>,
    pub limit: Option<u32>,
    pub project: Option<String>,
}

/// Which recall receipts to list: the caller's own (`mine`, the default)
/// or every principal's (an admin only), a page size and the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallsQuery {
    pub mine: bool,
    pub limit: Option<u32>,
    pub after: Option<String>,
}

impl Default for RecallsQuery {
    fn default() -> Self {
        Self {
            mine: true,
            limit: None,
            after: None,
        }
    }
}

/// Which part of the subject graph to read.
///
/// Around a subject to a depth (1 or 2) or, with none, the most-linked
/// subjects; a kind, a topic, a node limit (up to 500; the instance's default
/// is 200) and the project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GraphQuery {
    pub subject: Option<SubjectKey>,
    pub kind: Option<FactKindId>,
    pub topic: Option<TopicId>,
    pub depth: Option<u8>,
    pub limit: Option<u32>,
    pub project: Option<String>,
}

/// Which disputes to list: a status, a page size, the cursor and the project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisputeQuery {
    pub status: Option<DisputeState>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub project: Option<String>,
}

fn statuses(statuses: &[FactStatus]) -> String {
    statuses
        .iter()
        .map(|status| status.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

impl SearchQuery {
    pub(crate) fn encode(&self, url: &mut Url) {
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("q", &self.q);
            if let Some(kind) = &self.kind {
                pairs.append_pair("kind", kind.as_str());
            }
            if !self.statuses.is_empty() {
                pairs.append_pair("status", &statuses(&self.statuses));
            }
            if let Some(limit) = self.limit {
                pairs.append_pair("limit", &limit.to_string());
            }
            if let Some(project) = &self.project {
                pairs.append_pair("project", project);
            }
        }
        strip_empty_query(url);
    }
}

impl RecallsQuery {
    pub(crate) fn encode(&self, url: &mut Url) {
        {
            let mut pairs = url.query_pairs_mut();
            if !self.mine {
                pairs.append_pair("mine", "false");
            }
            if let Some(limit) = self.limit {
                pairs.append_pair("limit", &limit.to_string());
            }
            if let Some(after) = &self.after {
                pairs.append_pair("after", after);
            }
        }
        strip_empty_query(url);
    }
}

impl GraphQuery {
    pub(crate) fn encode(&self, url: &mut Url) {
        {
            let mut pairs = url.query_pairs_mut();
            if let Some(subject) = &self.subject {
                pairs.append_pair("subject", &subject.to_string());
            }
            if let Some(kind) = &self.kind {
                pairs.append_pair("kind", kind.as_str());
            }
            if let Some(topic) = &self.topic {
                pairs.append_pair("topic", topic.as_str());
            }
            if let Some(depth) = self.depth {
                pairs.append_pair("depth", &depth.to_string());
            }
            if let Some(limit) = self.limit {
                pairs.append_pair("limit", &limit.to_string());
            }
            if let Some(project) = &self.project {
                pairs.append_pair("project", project);
            }
        }
        strip_empty_query(url);
    }
}

impl DisputeQuery {
    pub(crate) fn encode(&self, url: &mut Url) {
        {
            let mut pairs = url.query_pairs_mut();
            if let Some(status) = self.status {
                pairs.append_pair("status", status.as_str());
            }
            if let Some(limit) = self.limit {
                pairs.append_pair("limit", &limit.to_string());
            }
            if let Some(after) = &self.after {
                pairs.append_pair("after", after);
            }
            if let Some(project) = &self.project {
                pairs.append_pair("project", project);
            }
        }
        strip_empty_query(url);
    }
}
