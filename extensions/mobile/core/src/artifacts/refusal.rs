//! Why a broker call or a content write gave no answer. `Code` carries the
//! broker's `error_key` as written, so the host maps it onto its own words.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveFault {
    Code(String),
    Offline,
    Failed,
    NotSignedIn,
    ToolError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PutFault {
    Stale,
    NotSignedIn,
    Other,
}
