//! The phone's Runs words in English.

use super::PhoneRunsWords;

#[must_use]
pub(super) const fn text(key: PhoneRunsWords) -> &'static str {
    match key {
        PhoneRunsWords::Runs => "Runs",
        PhoneRunsWords::Run => "Run",
        PhoneRunsWords::StartARun => "Start a run",
        PhoneRunsWords::ShowRuns => "Show runs",
        PhoneRunsWords::All => "All",
        PhoneRunsWords::Active => "Active",
        PhoneRunsWords::Finished => "Finished",
        PhoneRunsWords::RowLabel => "{{title}}, {{state}}, {{mode}} by {{agent}}, updated {{when}}",
        PhoneRunsWords::RowWaiting => ", {{count}} waiting for approval",
        PhoneRunsWords::StartedTitle => "The run started",
        PhoneRunsWords::StartedBody => "It runs on the instance; its log streams as it goes.",
        PhoneRunsWords::OpenRun => "Open run",
        PhoneRunsWords::NoRuns => "No runs yet.",
        PhoneRunsWords::RunsAppear => {
            "Runs started here, on the instance or from the desktop appear here."
        },
        PhoneRunsWords::NoMatch => "No runs match this filter.",
        PhoneRunsWords::ChooseAll => "Choose All to see every run.",
        PhoneRunsWords::WhatRuns => "runs",
        PhoneRunsWords::ShowOlder => "Show older runs",
        PhoneRunsWords::EventLabel => "{{kind}}: {{text}} at {{when}}",
        PhoneRunsWords::Refused => "The instance refused that",
        PhoneRunsWords::HasFinished => "This run has finished.",
        PhoneRunsWords::Steer => "Steer the run",
        PhoneRunsWords::SteerHint => "Tell the agent what to do next",
        PhoneRunsWords::Send => "Send",
        PhoneRunsWords::StopHeading => "Stop the run",
        PhoneRunsWords::CancelAsk => "Cancel this run?",
        PhoneRunsWords::CancelBody => "The agent stops where it is.",
        PhoneRunsWords::CancelNext => {
            "Press Cancel run again to stop it, or Back to keep it running."
        },
        PhoneRunsWords::CancelRun => "Cancel run",
        PhoneRunsWords::Cancelling => "Cancelling the run",
        PhoneRunsWords::HeaderLabel => "{{mode}} by {{agent}}, {{state}}. Started {{when}}.",
        PhoneRunsWords::ModeBy => "{{mode}} by {{agent}}",
        PhoneRunsWords::WhatOutputs => "outputs",
        PhoneRunsWords::NoOutputs => "No outputs yet.",
        PhoneRunsWords::OutputsAppear => "What the run returns appears here.",
        PhoneRunsWords::Outputs => "Outputs",
        PhoneRunsWords::WhatRun => "the run",
        PhoneRunsWords::NothingYet => "Nothing has happened yet.",
        PhoneRunsWords::EventsAppear => "Events appear here as the run streams them.",
        PhoneRunsWords::Log => "Log",
        PhoneRunsWords::AddressFault => {
            "Remove the user name or password from the address. A run never carries sign-in details."
        },
        PhoneRunsWords::ModeRemote => "Mode: Remote, on the instance",
        PhoneRunsWords::Unavailable => "Unavailable",
        PhoneRunsWords::ModeUnavailable => "Mode: Remote, unavailable. {{why}}",
        PhoneRunsWords::Mode => "Mode",
        PhoneRunsWords::StartRefused => "The instance refused the run",
        PhoneRunsWords::StartRun => "Start run",
        PhoneRunsWords::Agent => "Agent",
        PhoneRunsWords::Prompt => "Prompt",
        PhoneRunsWords::PromptHint => "What should the agent do?",
        PhoneRunsWords::Repository => "Repository",
        PhoneRunsWords::RepositoryHint => "Optional. The run checks it out first.",
        PhoneRunsWords::BranchOrTag => "Branch or tag",
        PhoneRunsWords::WhatAgents => "agents",
        PhoneRunsWords::NoAgent => "No agent is available.",
        PhoneRunsWords::AgentsAppear => "Agents the instance offers appear here.",
    }
}
