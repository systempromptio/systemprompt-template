//! The working pane's words in English.

use super::ArtifactWords;

#[must_use]
pub(super) const fn text(key: ArtifactWords) -> &'static str {
    match key {
        ArtifactWords::Pane => "Working pane",
        ArtifactWords::Submit => "Submit",
        ArtifactWords::Required => "Fill in this field.",
        ArtifactWords::NotANumber => "Enter a number, such as 42 or 3.5.",
        ArtifactWords::CopyTable => "Copy table",
        ArtifactWords::EmptyTable => "No rows yet.",
        ArtifactWords::EmptyList => "No items yet.",
        ArtifactWords::EmptyChart => "No values to chart yet.",
        ArtifactWords::EmptyText => "No text yet.",
        ArtifactWords::Done => "done",
        ArtifactWords::NotDone => "not done",
        ArtifactWords::Yes => "Yes",
        ArtifactWords::No => "No",
        ArtifactWords::KindText => "Document",
        ArtifactWords::KindTable => "Table",
        ArtifactWords::KindList => "List",
        ArtifactWords::KindChart => "Chart",
        ArtifactWords::KindForm => "Form",
        ArtifactWords::Version => "Version {{n}}",
        ArtifactWords::RowOne => "{{count}} row",
        ArtifactWords::RowOther => "{{count}} rows",
        ArtifactWords::CmdSubmit => "Submit the form",
        ArtifactWords::CmdCopyTable => "Copy the table",
    }
}
