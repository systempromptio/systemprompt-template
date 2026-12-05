//! What a person can ask of an inline artifact.

use super::body::Value;
use super::edit::{EditOp, EditTarget};
use crate::row::RowRef;

#[derive(Debug, Clone, PartialEq)]
pub enum ArtifactIntent {
    Toggle(RowRef),
    OpenInPane(RowRef),
    Copy(RowRef),
    SortBy {
        id: RowRef,
        column: String,
    },
    Filter {
        id: RowRef,
        text: String,
    },
    ClearFilter(RowRef),
    SetField {
        id: RowRef,
        key: String,
        value: Value,
    },
    Submit(RowRef),
    ToggleList,
    CloseList,
    // Why: close the list, open that artifact and bring its row into view.
    ShowFromList(RowRef),
    Retry,
    BeginEdit {
        id: RowRef,
        target: EditTarget,
    },
    CancelEdit(RowRef),
    Edit {
        id: RowRef,
        op: EditOp,
    },
    OpenVersions(RowRef),
    CloseVersions(RowRef),
    PreviewVersion {
        id: RowRef,
        version: Option<u32>,
    },
    DismissEditProblem(RowRef),
    Keep(RowRef),
    Pin(RowRef),
    Unpin(RowRef),
    OpenInDrive(RowRef),
    Refresh(RowRef),
    ConfirmDeclare(RowRef),
    DeclineDeclare(RowRef),
    AllowConnector(RowRef),
    DenyConnector(RowRef),
    RunAction {
        id: RowRef,
        action: String,
    },
    ActionDecided {
        id: RowRef,
        action: String,
        allow: bool,
    },
    DismissLiveProblem(RowRef),
}
