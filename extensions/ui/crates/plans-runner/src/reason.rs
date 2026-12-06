//! Why a phase waits or is blocked, as a code with its values: the views
//! say it in the person's language, a prompt to a model names the code.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use systemprompt_device_members::routines::plans::{ActivityMessage, MessagePart};

pub mod code {
    pub const PLAIN: &str = "plain";
    pub const SESSION_FAILED: &str = "sessionFailed";
    pub const NO_REASON: &str = "noReason";
    pub const CHECK_FAILED: &str = "checkFailed";
    pub const NO_TESTS: &str = "noTests";
    pub const COUNT_UNKNOWN: &str = "countUnknown";
    pub const FEWER: &str = "fewer";
    pub const NO_COMMAND: &str = "noCommand";
    pub const TIMEOUT: &str = "timeout";
    pub const NO_CHECK: &str = "noCheck";
    pub const NOTHING_TO_RUN: &str = "nothingToRun";
    pub const NOT_PLAN_FOLDER: &str = "notPlanFolder";
    pub const LOG: &str = "log";
    pub const COULD_NOT_START: &str = "couldNotStart";
    pub const TIMED_OUT: &str = "timedOut";
    pub const NOT_FOUND: &str = "notFound";
    pub const NOT_EXECUTABLE: &str = "notExecutable";
    pub const NO_RESULT: &str = "noResult";
    pub const JUDGE_FAILED: &str = "judgeFailed";
    pub const NO_VERDICT: &str = "noVerdict";
    pub const UNAPPROVED: &str = "unapproved";
    pub const WITHHELD: &str = "withheld";
    pub const NO_ENGINE: &str = "noEngine";
    pub const MODE_UNAVAILABLE: &str = "modeUnavailable";
    pub const START_FAILED: &str = "startFailed";
    pub const STORE: &str = "store";
    pub const NOT_ACTIVATED: &str = "notActivated";
    pub const CLOSED: &str = "closed";
    pub const LEFT_RUNNING: &str = "leftRunning";
    pub const RUNS_UNREADABLE: &str = "runsUnreadable";
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Reason {
    pub code: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<Box<Self>>,
}

impl Reason {
    pub fn code(code: &str) -> Self {
        Self {
            code: code.to_owned(),
            ..Self::default()
        }
    }

    // Why: text a model or a check wrote is its own and is kept as it is.
    pub fn plain(text: &str) -> Self {
        Self::code(code::PLAIN).with("text", text)
    }

    #[must_use]
    pub fn with(mut self, key: &str, value: &(impl ToString + ?Sized)) -> Self {
        self.values.insert(key.to_owned(), value.to_string());
        self
    }

    #[must_use]
    pub fn caused(mut self, cause: Self) -> Self {
        self.cause = Some(Box::new(cause));
        self
    }

    pub fn for_model(&self) -> String {
        let own = if self.code == code::PLAIN {
            self.values.get("text").cloned().unwrap_or_default()
        } else if self.values.is_empty() {
            self.code.clone()
        } else {
            let values: Vec<String> = self
                .values
                .iter()
                .map(|(key, value)| format!("{key}={value}"))
                .collect();
            format!("{} ({})", self.code, values.join(", "))
        };
        match &self.cause {
            Some(cause) => format!("{own}: {}", cause.for_model()),
            None => own,
        }
    }

    // Why: the reserve English of the catalogue, or the code and its values
    // when the catalogue cannot say it.
    pub fn text(&self) -> String {
        let cause = self.cause.as_ref().map(|cause| cause.text());
        crate::message::english(&self.code, &self.values, cause.as_deref())
            .unwrap_or_else(|| self.for_model())
    }

    // Why: the activity log keeps the code, its values and the catalogue's
    // English; wording in the person's language is the views'.
    pub fn activity(&self) -> ActivityMessage {
        ActivityMessage {
            code: self.code.clone(),
            values: self.values.clone(),
            text: self.text(),
            cause: self.cause.as_ref().map(|cause| MessagePart {
                code: cause.code.clone(),
                values: cause.values.clone(),
                text: cause.text(),
            }),
        }
    }
}
