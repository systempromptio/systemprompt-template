//! Where a plan runs and how much of it one run takes on.

use systemprompt_device_members::routines::RunPlace;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanRunMode {
    Local,
    Farm,
}

impl PlanRunMode {
    pub const fn place(self) -> RunPlace {
        match self {
            Self::Local => RunPlace::Local,
            Self::Farm => RunPlace::Farm,
        }
    }
}

// Why: Run takes on every phase left; Run next stops once the next pending
// phase ends, as DynWork's run with a step does.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum PlanRunScope {
    #[default]
    All,
    NextPhase,
}
