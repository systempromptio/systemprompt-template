//! One way to read a plane's declaration text, whichever door it came in.
//!
//! Every plane treats a missing file as an empty declaration — the loader
//! that seeds an instance does, so drift must too — and every plane reads
//! from the composed services root, so a kit that ships the file declares
//! through the same door. Uploaded text skips both: it is the declaration,
//! whole, and the plane parses it as it would the file.

use crate::env::AdminEnv;

use std::path::PathBuf;

use super::plane::DeclarationSource;
use crate::error::{AdminError, AdminResult};

// Why: `None` only for an absent file on disk; uploaded text is always the
// whole declaration.
pub fn read_or_text(
    env: &AdminEnv,
    from: DeclarationSource<'_>,
    source_file: &'static str,
) -> AdminResult<Option<String>> {
    match from {
        DeclarationSource::Text(text) => Ok(Some(text.to_owned())),
        DeclarationSource::Disk => {
            let path: PathBuf = env.active_services_root().join(source_file);
            match std::fs::read_to_string(&path) {
                Ok(s) => Ok(Some(s)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(AdminError::invalid("a declaration could not be read", e)),
            }
        },
    }
}

/// Why a plane's declaration text could not be read.
#[derive(Debug, thiserror::Error)]
// Why: lint-ok: core-duplicate a plane-text read error, not an identity one
pub enum DeclarationError {
    #[error("the declaration is not valid YAML")]
    Yaml(#[from] serde_yaml::Error),
    #[cfg(feature = "gateway")]
    #[error(transparent)]
    Policy(#[from] systemprompt::gateway::GatewayPolicyError),
    #[error(transparent)]
    Governance(#[from] systemprompt::governance::policy::GovernanceConfigError),
    #[error("{0} is not a mapping")]
    NotMapping(&'static str),
    #[error("{list}[{index}] lacks model_pattern or provider")]
    Incomplete { list: &'static str, index: usize },
    #[error("{list} repeats id `{id}`")]
    Repeated { list: &'static str, id: String },
}
