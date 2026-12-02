//! The schedule page's words in English.

use super::ScheduleWords;

#[must_use]
pub(super) const fn text(key: ScheduleWords) -> &'static str {
    match key {
        ScheduleWords::Title => "Schedule",
        ScheduleWords::PageLabel => "Schedule {{name}}",
        ScheduleWords::Status => "Status",
        ScheduleWords::Active => "Active",
        ScheduleWords::Agent => "Agent",
        ScheduleWords::Cadence => "Cadence",
        ScheduleWords::NextRun => "Next run",
        ScheduleWords::NoNextRun => "No run planned",
        ScheduleWords::LastRun => "Last run",
        ScheduleWords::NeverRan => "Has not run yet",
        ScheduleWords::Pause => "Pause",
        ScheduleWords::Resume => "Resume",
        ScheduleWords::RunNow => "Run now",
        ScheduleWords::Runs => "Runs",
        ScheduleWords::AllRuns => "Open all runs",
        ScheduleWords::ScheduleRuns => "Runs of this schedule",
        ScheduleWords::RunsNotOffered => {
            "Not offered on the phone yet: its client cannot list the runs of one schedule. Open all runs to find them."
        },
        ScheduleWords::Questions => "Questions and replies",
        ScheduleWords::QuestionsHint => {
            "A run that asks something shows its question on the run's page, with a reply field under it."
        },
        ScheduleWords::Answer => "Answer here",
        ScheduleWords::AnswerNotOffered => {
            "Not offered on the phone yet: its client has no call to answer a scheduled run's question from here."
        },
        ScheduleWords::Proposals => "Proposed changes",
        ScheduleWords::ProposalsHint => {
            "An agent can propose to create, change or remove a schedule; the proposal waits for your answer."
        },
        ScheduleWords::Review => "Review a proposal",
        ScheduleWords::ProposalNotOffered => {
            "Not offered on the phone yet: its client has no call to read, accept or reject a proposal."
        },
        ScheduleWords::Manage => "Manage",
        ScheduleWords::Edit => "Edit",
        ScheduleWords::Delete => "Delete",
        ScheduleWords::ManageNotOffered => {
            "Not offered on the phone yet: its client has no call to edit or delete a schedule."
        },
        ScheduleWords::Gone => "This schedule is no longer listed.",
        ScheduleWords::GoneNext => "Go back to the schedules to see the ones there are.",
    }
}
