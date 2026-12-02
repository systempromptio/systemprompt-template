//! Every word the working pane shows that is not the agent's, so the view
//! bodies hold none.

use super::model::ArtifactKind;

pub(crate) const PANE: &str = "Working pane";
pub(crate) const SUBMIT: &str = "Submit";
pub(crate) const REQUIRED: &str = "Fill in this field.";
pub(crate) const NOT_A_NUMBER: &str = "Enter a number, such as 42 or 3.5.";
pub(crate) const COPY_TABLE: &str = "Copy table";
pub(crate) const EMPTY_TABLE: &str = "No rows yet.";
pub(crate) const EMPTY_LIST: &str = "No items yet.";
pub(crate) const EMPTY_CHART: &str = "No values to chart yet.";
pub(crate) const EMPTY_TEXT: &str = "No text yet.";
pub(crate) const DONE: &str = "done";
pub(crate) const NOT_DONE: &str = "not done";
pub(crate) const YES: &str = "Yes";
pub(crate) const NO: &str = "No";

pub(crate) const fn kind(kind: ArtifactKind) -> &'static str {
    match kind {
        ArtifactKind::Text => "Document",
        ArtifactKind::Table => "Table",
        ArtifactKind::List => "List",
        ArtifactKind::Chart => "Chart",
        ArtifactKind::Form => "Form",
    }
}

#[must_use]
pub(crate) fn version(n: u32) -> String {
    format!("Version {n}")
}

#[must_use]
pub(crate) fn rows(n: usize) -> String {
    if n == 1 {
        "1 row".to_owned()
    } else {
        format!("{n} rows")
    }
}
