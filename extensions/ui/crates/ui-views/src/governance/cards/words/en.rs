//! What the Governance cards say in English.

use super::CardWords;

#[must_use]
pub(super) const fn text(key: CardWords) -> &'static str {
    match key {
        CardWords::Filter => "Show",
        CardWords::FilterAll => "All decisions",
        CardWords::FilterAllowed => "Allowed",
        CardWords::FilterDenied => "Denied",
        CardWords::FilterTitle => "Show decisions",
        CardWords::Today => "Today",
        CardWords::Yesterday => "Yesterday",
        CardWords::Earlier => "Earlier",
        CardWords::Allowed => "Allowed",
        CardWords::Warned => "Warned",
        CardWords::Asked => "Asked",
        CardWords::Denied => "Denied",
        CardWords::Pending => "Waiting",
        CardWords::Loading => "Loading decisions",
        CardWords::EmptyTitle => "No decisions yet.",
        CardWords::EmptyNext => {
            "Each tool call your agents make is listed here with what the instance decided."
        },
        CardWords::NoMatch => "No decisions match.",
        CardWords::Unavailable => "Governance unavailable",
        CardWords::NotHere => "Not available here",
        CardWords::Retry => "Try again",
        CardWords::Refresh => "Refresh",
        CardWords::More => "Show older decisions",
        CardWords::StaleSince => "Shown from {{when}}. {{cause}}",
        CardWords::NotDone => "That did not go through. {{cause}}",
        CardWords::FactOutcome => "Outcome",
        CardWords::FactTool => "Tool",
        CardWords::FactSubject => "Acted on",
        CardWords::FactPolicy => "Policy",
        CardWords::FactReason => "Reason",
        CardWords::FactSource => "Set by",
        CardWords::FactWhen => "When",
        CardWords::FactSession => "Session",
        CardWords::FactTrace => "Trace",
        CardWords::Gone => "This decision is no longer listed.",
        CardWords::RowSaid => "{{outcome}}: {{call}}, {{when}}",
        CardWords::Decisions => "Decisions",
    }
}
