//! The filter of a fact listing,
//! `systemprompt::models::brain::client::FactQuery`, written onto a route's URL
//! as the instance's query parameters.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

pub use systemprompt::models::brain::client::FactQuery;
use url::Url;

pub(crate) fn encode(query: &FactQuery, url: &mut Url) {
    url.query_pairs_mut().extend_pairs(query.pairs());
    strip_empty_query(url);
}

pub(crate) fn strip_empty_query(url: &mut Url) {
    if url.query().is_some_and(str::is_empty) {
        url.set_query(None);
    }
}
