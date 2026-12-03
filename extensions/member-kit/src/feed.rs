//! [`TeamFeed`]: the seam one member posts a line into a named team
//! channel through, without linking the member that owns the channels.
//!
//! The messaging member provides the [`DynTeamFeed`]; a member that wants its
//! events visible in the team's conversations resolves it as optional and
//! posts nothing when it is absent.

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use systemprompt::identifiers::UserId;

#[derive(Debug)]
pub struct TeamFeedError(Box<dyn Error + Send + Sync>);

impl TeamFeedError {
    #[must_use]
    pub fn new(source: impl Error + Send + Sync + 'static) -> Self {
        Self(Box::new(source))
    }
}

impl fmt::Display for TeamFeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the team channel refused the post")
    }
}

impl Error for TeamFeedError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.0.as_ref())
    }
}

/// Posts one line into a named channel as a user, creating the channel when
/// it does not exist yet.
///
/// `#[async_trait]` because members resolve the feed as `Arc<dyn TeamFeed>`
/// from whichever member provides it.
#[async_trait]
pub trait TeamFeed: Send + Sync {
    async fn post(&self, channel: &str, author: &UserId, body: &str) -> Result<(), TeamFeedError>;
}

pub type DynTeamFeed = Arc<dyn TeamFeed>;
