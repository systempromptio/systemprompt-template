//! Why a broker call or a content write gave no answer. `Code` carries the
//! broker's `error_key` as written, so the host maps it onto its own words;
//! a 401 from the auth middleware, which has no `error_key`, reads as
//! `reauth`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveFault {
    Code(String),
    Offline,
    Failed,
    NotSignedIn,
    ToolError,
    NoContext,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PutFault {
    Stale(Option<String>),
    NotSignedIn,
    Refused(LiveFault),
}
