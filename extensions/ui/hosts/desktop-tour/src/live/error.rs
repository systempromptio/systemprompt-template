//! Why a live tour scene could not be built from what the services reported.

use std::path::PathBuf;

use systemprompt_engine::run::EngineError;
use systemprompt_engine::store::{IdError, SessionId};
use systemprompt_ui_desktop::live::error::LiveError;
use systemprompt_ui_desktop::live::launch::RuntimeStartError;
use systemprompt_ui_desktop::live::start_error::StartError;

/// A scene the live window could not reach, or a reading that failed.
#[derive(Debug, thiserror::Error)]
pub enum SceneError {
    #[error(
        "the data root has no signed-in account: sign one in first with \
         `harness login --stdin --instance <url> --data-root <dir>`"
    )]
    NotSignedIn,
    #[error("the instance does not admit {0}")]
    NotAdmitted(&'static str),
    #[error("the session {} did not open", .0.as_str())]
    NotOpened(SessionId),
    #[error("{0}")]
    Unmet(&'static str),
    #[error("a fixture did not decode: {0}")]
    Fixture(#[from] serde_json::Error),
    #[error("a fixture id is not valid: {0}")]
    Id(#[from] IdError),
    #[error("the project {} could not be created: {source}", path.display())]
    Project {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error(transparent)]
    Live(#[from] LiveError),
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error(transparent)]
    Runtime(#[from] RuntimeStartError),
    #[error(transparent)]
    Services(#[from] StartError),
}
