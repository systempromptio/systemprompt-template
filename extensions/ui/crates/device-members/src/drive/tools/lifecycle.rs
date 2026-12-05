//! The Drive tools that change where a document lives or what it is called:
//! move it to the Drive's trash, rename it and move it to another folder.
//!
//! The instance decides each one: an agent may trash a document only where
//! its policy grants the `trash` capability, and moving one needs the owner's
//! rights. A refusal answers a line telling the model to leave the change to
//! the person rather than one suggesting a proposal, which cannot rename,
//! move or trash anything. A trashed document stays in the Drive's trash,
//! where the person can restore it, until the instance purges it.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use serde::Deserialize;
use serde_json::{Value, json};
use systemprompt::drive::client::DriveClient;
use systemprompt::drive::error::DriveError;
use systemprompt::identifiers::{DocumentFolderId, DocumentId};
use systemprompt::models::sessions::DriveWrite;

use super::{DriveOperation, ToolAnswer};
use crate::drive::agent;

fn refusal_text(error: &DriveError, verb: &str) -> String {
    match error {
        DriveError::AgentRefused { .. } => format!(
            "The instance does not let the agent {verb} this document; ask the user to {verb} it \
             themselves."
        ),
        DriveError::Forbidden { .. } => {
            format!("This account may not {verb} that document.")
        },
        other => agent::failure_text(other),
    }
}

#[derive(Deserialize)]
pub(super) struct TrashInput {
    document_id: DocumentId,
}

pub(super) struct Trash;

impl DriveOperation for Trash {
    type Input = TrashInput;
    const NAME: &'static str = "drive_trash";
    const TITLE: &'static str = "Move a Drive document to the trash";
    const DESCRIPTION: &'static str = "Move a Drive document to the Drive's trash. It is not deleted: it leaves listings and \
        reads, its open proposals are rejected, and the user can restore it from the trash until the instance purges it.";

    // JSON: the input schema, as JSON Schema.
    fn schema() -> Value {
        json!({ "type": "object", "required": ["document_id"], "properties": {
            "document_id": { "type": "string", "description": "The document's id." }
        }})
    }

    fn target(input: &TrashInput) -> String {
        input.document_id.to_string()
    }

    fn write(input: &TrashInput) -> Option<DriveWrite> {
        Some(DriveWrite::Trash {
            document_id: input.document_id.clone(),
        })
    }

    fn failure(error: &DriveError) -> String {
        refusal_text(error, "trash")
    }

    async fn call(client: DriveClient, input: TrashInput) -> Result<ToolAnswer, DriveError> {
        client.trash(&input.document_id).await?;
        Ok(format!(
            "Moved document {} to the Drive's trash; the user can restore it from there.",
            input.document_id
        )
        .into())
    }
}

#[derive(Deserialize)]
pub(super) struct RenameInput {
    document_id: DocumentId,
    name: String,
}

pub(super) struct Rename;

impl DriveOperation for Rename {
    type Input = RenameInput;
    const NAME: &'static str = "drive_rename";
    const TITLE: &'static str = "Rename a Drive document";
    const DESCRIPTION: &'static str = "Rename a Drive document; its text and revisions are unchanged. The instance keeps the \
        document's format, so name it without changing its kind.";

    // JSON: the input schema, as JSON Schema.
    fn schema() -> Value {
        json!({ "type": "object", "required": ["document_id", "name"], "properties": {
            "document_id": { "type": "string", "description": "The document's id." },
            "name": { "type": "string", "description": "The document's new name." }
        }})
    }

    fn target(input: &RenameInput) -> String {
        input.document_id.to_string()
    }

    fn write(input: &RenameInput) -> Option<DriveWrite> {
        Some(DriveWrite::Rename {
            document_id: input.document_id.clone(),
            name: input.name.clone(),
        })
    }

    fn failure(error: &DriveError) -> String {
        refusal_text(error, "rename")
    }

    async fn call(client: DriveClient, input: RenameInput) -> Result<ToolAnswer, DriveError> {
        if input.name.trim().is_empty() {
            return Err(DriveError::InvalidInput {
                what: "a document needs a name",
            });
        }
        let renamed = client.rename(&input.document_id, &input.name).await?;
        Ok(format!("Renamed document {} to {:?}.", renamed.id, renamed.name).into())
    }
}

#[derive(Deserialize)]
pub(super) struct MoveInput {
    document_id: DocumentId,
    #[serde(default)]
    folder_id: Option<DocumentFolderId>,
}

pub(super) struct Move;

impl DriveOperation for Move {
    type Input = MoveInput;
    const NAME: &'static str = "drive_move";
    const TITLE: &'static str = "Move a Drive document";
    const DESCRIPTION: &'static str = "Move a Drive document into a folder, the folder id taken from drive_list; without \
        `folder_id` it moves to the root of the Drive.";

    // JSON: the input schema, as JSON Schema.
    fn schema() -> Value {
        json!({ "type": "object", "required": ["document_id"], "properties": {
            "document_id": { "type": "string", "description": "The document's id." },
            "folder_id": { "type": "string", "description": "The folder to move it into; omit it for the Drive's root." }
        }})
    }

    fn target(input: &MoveInput) -> String {
        input.document_id.to_string()
    }

    fn write(input: &MoveInput) -> Option<DriveWrite> {
        Some(DriveWrite::Move {
            document_id: input.document_id.clone(),
            folder_id: input.folder_id.clone(),
        })
    }

    fn failure(error: &DriveError) -> String {
        refusal_text(error, "move")
    }

    async fn call(client: DriveClient, input: MoveInput) -> Result<ToolAnswer, DriveError> {
        let moved = client
            .move_document(&input.document_id, input.folder_id.as_ref())
            .await?;
        let place = input.folder_id.map_or_else(
            || "the Drive's root".to_owned(),
            |folder| format!("folder {folder}"),
        );
        Ok(format!("Moved document {} into {place}.", moved.id).into())
    }
}
