//! What the Artifacts section says in English.

use super::ArtifactSay;

#[must_use]
pub(super) const fn text(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::Expand => "Expand",
        ArtifactSay::Collapse => "Collapse",
        ArtifactSay::OpenInPane => "Open in pane",
        ArtifactSay::Copy => "Copy table",
        ArtifactSay::Copied => "Copied",
        ArtifactSay::Filter => "Filter rows",
        ArtifactSay::ClearFilter => "Clear filter",
        ArtifactSay::NoMatch => "No rows match the filter.",
        ArtifactSay::SortedAsc => "Sorted ascending",
        ArtifactSay::SortedDesc => "Sorted descending",
        ArtifactSay::Submit => "Submit",
        ArtifactSay::Sending => "Sending",
        ArtifactSay::Sent => "Sent",
        ArtifactSay::NotSent => "Not sent. Try again.",
        ArtifactSay::Stale => "This form has a newer version. Check it, then submit again.",
        ArtifactSay::Withheld => "Not available on this device yet.",
        ArtifactSay::Unreadable => "The artifact could not be read.",
        ArtifactSay::Retry => "Retry",
        ArtifactSay::Required => "Required",
        ArtifactSay::KindText => "Text",
        ArtifactSay::KindTable => "Table",
        ArtifactSay::KindList => "List",
        ArtifactSay::KindChart => "Chart",
        ArtifactSay::KindForm => "Form",
        ArtifactSay::Version => "Version {{n}}",
        ArtifactSay::Count => "{{n}} artifacts",
        ArtifactSay::CountOne => "1 artifact",
        ArtifactSay::ListTitle => "Artifacts in this chat",
        ArtifactSay::Empty => "No artifacts in this chat yet.",
        ArtifactSay::Loading => "Loading",
        ArtifactSay::More => "More",
    }
}
