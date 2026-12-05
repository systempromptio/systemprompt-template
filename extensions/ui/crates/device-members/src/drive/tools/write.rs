//! The Drive tools that write: propose an edit, create a document and
//! comment.
//!
//! A proposed edit's `document_id` and `base_revision` default to the
//! document the session is bound to in the working pane. Every answer here
//! carries a [`DocumentEditReceipt`] as metadata naming the document it
//! changed, so the shell can open it and read the Drive again.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use crate::work::model::{DocumentEditReceipt, WorkContext};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use systemprompt::drive::client::{DriveClient, EditOutcome};
use systemprompt::drive::error::DriveError;
use systemprompt::identifiers::{DocumentFolderId, DocumentId, DocumentRevisionId};
use systemprompt::models::documents::client::DriveAnchor;
use systemprompt::models::sessions::DriveWrite;

use super::{DriveOperation, ToolAnswer, derived_schema};
use crate::drive::agent;
use crate::drive::kind::DocumentKind;
use crate::drive::ops::ProposeOp;

#[derive(Deserialize, JsonSchema)]
pub(super) struct DriveProposeInput {
    #[schemars(
        description = "The document's id; defaults to the document open in the working pane."
    )]
    #[serde(default)]
    document_id: Option<DocumentId>,
    #[schemars(description = "The edit operations, in order.")]
    ops: Vec<ProposeOp>,
    #[schemars(
        description = "The revision the ops were written against; defaults to the revision open in the working pane."
    )]
    #[serde(default)]
    base_revision: Option<DocumentRevisionId>,
    #[schemars(description = "One line saying what the change is for.")]
    #[serde(default)]
    message: Option<String>,
}

pub(super) struct DrivePropose;

impl DriveOperation for DrivePropose {
    type Input = DriveProposeInput;
    const NAME: &'static str = "drive_propose_edit";
    const TITLE: &'static str = "Propose an edit to a Drive document";
    const DESCRIPTION: &'static str = "Propose changes to a Drive document; a person reviews them before they land. Read it first and \
        pass its revision as `base_revision`. Each op is an object named by `op`: replace_text {node, expected_hash, text}, \
        insert_after {node, text}, delete {node}, append_markdown {markdown} or str_replace {old_str, new_str}. While a \
        document is open in the working pane, `document_id` and `base_revision` default to it.";

    // JSON: the input schema, derived from the input type.
    fn schema() -> Value {
        derived_schema::<DriveProposeInput>()
    }

    fn target(input: &DriveProposeInput) -> String {
        input
            .document_id
            .as_ref()
            .map_or_else(|| "*".to_owned(), ToString::to_string)
    }

    fn bind(mut input: DriveProposeInput, work: Option<&WorkContext>) -> DriveProposeInput {
        let Some((bound, revision)) = work.and_then(WorkContext::document) else {
            return input;
        };
        match &input.document_id {
            None => {
                input.document_id = Some(bound.clone());
                if input.base_revision.is_none() {
                    input.base_revision = revision.cloned();
                }
            },
            Some(named) if named == bound && input.base_revision.is_none() => {
                input.base_revision = revision.cloned();
            },
            Some(_) => {},
        }
        input
    }

    fn write(input: &DriveProposeInput) -> Option<DriveWrite> {
        Some(DriveWrite::ProposeEdit {
            document_id: input.document_id.clone()?,
            base_revision: input.base_revision.clone(),
            ops: input.ops.iter().cloned().map(Into::into).collect(),
            message: input.message.clone(),
        })
    }

    async fn call(client: DriveClient, input: DriveProposeInput) -> Result<ToolAnswer, DriveError> {
        let DriveProposeInput {
            document_id,
            ops,
            base_revision,
            message,
        } = input;
        let Some(document_id) = document_id else {
            return Err(DriveError::InvalidInput {
                what: "no document is open in the working pane; name document_id",
            });
        };
        let edit = agent::ProposeEdit {
            id: document_id.clone(),
            ops: ops.into_iter().map(Into::into).collect(),
            base_revision,
            message,
            context_id: None,
        };
        let output = agent::propose_edit(&client, edit).await?;
        let receipt = edit_receipt(document_id, &output.data);
        Ok(ToolAnswer::with_metadata(output.text, &receipt))
    }
}

fn edit_receipt(document_id: DocumentId, outcome: &EditOutcome) -> DocumentEditReceipt {
    match outcome {
        EditOutcome::Proposed(proposed) => DocumentEditReceipt::Proposed {
            document_id,
            proposal_id: proposed.proposal.id.clone(),
            revision_id: proposed.revision.id.clone(),
        },
        EditOutcome::Landed(landed) => DocumentEditReceipt::Landed {
            document_id,
            revision_id: landed.revision.id.clone(),
        },
    }
}

#[derive(Deserialize)]
pub(super) struct CreateInput {
    name: String,
    #[serde(default)]
    kind: DocumentKind,
    folder_id: Option<DocumentFolderId>,
}

pub(super) struct Create;

impl DriveOperation for Create {
    type Input = CreateInput;
    const NAME: &'static str = "drive_create";
    const TITLE: &'static str = "Create a Drive document";
    const DESCRIPTION: &'static str = "Create an empty Drive document and answer its id and revision; fill it with drive_propose_edit. `kind`: \
        markdown (default), text, html, word, spreadsheet, presentation. `folder_id` puts it in a folder.";

    // JSON: the input schema, as JSON Schema.
    fn schema() -> Value {
        json!({ "type": "object", "required": ["name"], "properties": {
            "name": { "type": "string", "description": "The document's name." },
            "kind": { "type": "string", "enum": ["markdown", "text", "html", "word", "spreadsheet", "presentation"] },
            "folder_id": { "type": "string", "description": "The folder to create it in." }
        }})
    }

    fn write(input: &CreateInput) -> Option<DriveWrite> {
        Some(DriveWrite::Create {
            name: input.name.clone(),
            template_id: input.kind.template_id().to_owned(),
            folder_id: input.folder_id.clone(),
        })
    }

    async fn call(client: DriveClient, input: CreateInput) -> Result<ToolAnswer, DriveError> {
        let template = input.kind.template_id();
        let output =
            agent::create_document(&client, template, &input.name, input.folder_id, None).await?;
        let receipt = DocumentEditReceipt::Created {
            document_id: output.data.document.id,
            revision_id: output.data.revision.id,
        };
        Ok(ToolAnswer::with_metadata(output.text, &receipt))
    }
}

#[derive(Deserialize)]
pub(super) struct CommentInput {
    document_id: DocumentId,
    node: String,
    quote: Option<String>,
    body: String,
}

pub(super) struct Comment;

impl DriveOperation for Comment {
    type Input = CommentInput;
    const NAME: &'static str = "drive_comment";
    const TITLE: &'static str = "Comment on a Drive document";
    const DESCRIPTION: &'static str = "Leave a comment on one node of a Drive document, the node id taken from drive_read. `quote` narrows \
        it to words inside that node. Use it to flag something for a person rather than to change the text.";

    // JSON: the input schema, as JSON Schema.
    fn schema() -> Value {
        json!({ "type": "object", "required": ["document_id", "node", "body"], "properties": {
            "document_id": { "type": "string", "description": "The document's id." },
            "node": { "type": "string", "description": "The node id the comment is pinned to." },
            "quote": { "type": "string", "description": "Words inside the node the comment is about." },
            "body": { "type": "string", "description": "The comment." }
        }})
    }

    fn target(input: &CommentInput) -> String {
        input.document_id.to_string()
    }

    fn write(input: &CommentInput) -> Option<DriveWrite> {
        Some(DriveWrite::Comment {
            document_id: input.document_id.clone(),
            body: input.body.clone(),
            anchor: DriveAnchor {
                node: input.node.clone(),
                find: input.quote.clone(),
            },
        })
    }

    async fn call(client: DriveClient, input: CommentInput) -> Result<ToolAnswer, DriveError> {
        let anchor = DriveAnchor {
            node: input.node,
            find: input.quote,
        };
        let output =
            agent::add_comment(&client, &input.document_id, &input.body, anchor, None).await?;
        let receipt = DocumentEditReceipt::Commented {
            document_id: input.document_id,
            comment_id: output.data.id,
        };
        Ok(ToolAnswer::with_metadata(output.text, &receipt))
    }
}
