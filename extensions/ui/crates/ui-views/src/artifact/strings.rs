//! Every word the working pane shows that is not the agent's, so the view
//! bodies hold none.

use super::model::ArtifactKind;

pub const PANE: &str = "Working pane";
pub const SUBMIT: &str = "Submit";
pub const REQUIRED: &str = "Fill in this field.";
pub const NOT_A_NUMBER: &str = "Enter a number, such as 42 or 3.5.";
pub const COPY_TABLE: &str = "Copy table";
pub const EMPTY_TABLE: &str = "No rows yet.";
pub const EMPTY_LIST: &str = "No items yet.";
pub const EMPTY_CHART: &str = "No values to chart yet.";
pub const EMPTY_TEXT: &str = "No text yet.";
pub const DONE: &str = "done";
pub const NOT_DONE: &str = "not done";
pub const YES: &str = "Yes";
pub const NO: &str = "No";

pub const fn kind(kind: ArtifactKind) -> &'static str {
    match kind {
        ArtifactKind::Text => "Document",
        ArtifactKind::Table => "Table",
        ArtifactKind::List => "List",
        ArtifactKind::Chart => "Chart",
        ArtifactKind::Form => "Form",
    }
}

#[must_use]
pub fn version(n: u32) -> String {
    format!("Version {n}")
}

#[must_use]
pub fn rows(n: usize) -> String {
    if n == 1 {
        "1 row".to_owned()
    } else {
        format!("{n} rows")
    }
}
