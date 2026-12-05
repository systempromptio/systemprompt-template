//! A run's words in English.

use super::RunWords;

#[must_use]
pub(super) const fn text(key: RunWords) -> &'static str {
    match key {
        RunWords::Running => "Running",
        RunWords::WaitingApproval => "Waiting for approval",
        RunWords::Idle => "Idle",
        RunWords::Offline => "Offline",
        RunWords::Completed => "Completed",
        RunWords::Failed => "Failed",
        RunWords::Cancelled => "Cancelled",
        RunWords::Released => "Paused until your next message",
        RunWords::ModeLocal => "Local",
        RunWords::ModeSandboxed => "Sandboxed",
        RunWords::ModeRemote => "Remote",
        RunWords::Started => "Started",
        RunWords::Finished => "Finished",
        RunWords::Error => "Error",
        RunWords::Step => "Step",
        RunWords::Message => "Message",
        RunWords::Tool => "Tool",
        RunWords::State => "State",
        RunWords::Event => "Event",
    }
}
