//! `artifact_propose_actions`: add or replace action buttons on a kept
//! artifact, marked undeclared until the person confirms them. The agent
//! cannot replace a document's content, so the change goes to the person as
//! a proposal (see [`super::revise`]).
//!
//! A tool action names a server and tool the operator's policy opens to
//! artifacts; anything else is refused here with a reason before a write.

use rmcp::ErrorData as McpError;
use serde_json::Value;
use systemprompt::models::RequestContext;
use systemprompt_artifact_wire::{Action, ActionRun};

use super::bind::confirm_of;
use super::drive::{self, fault};
use super::policy::PolicyView;
use super::tools::{ActionsInput, ProposedOutput};
use super::{ArtifactsToolset, revise};

pub(super) fn actions_of(values: &[Value], policy: &PolicyView) -> Result<Vec<Action>, McpError> {
    if values.is_empty() {
        return Err(McpError::invalid_params(
            "propose at least one action",
            None,
        ));
    }
    let mut out: Vec<Action> = Vec::new();
    for value in values {
        let action: Action =
            serde_json::from_value(value.clone()).map_err(|e| drive::unfit("an action", e))?;
        if action.id.trim().is_empty() || action.label.trim().is_empty() {
            return Err(McpError::invalid_params(
                "every action needs an id and a label",
                None,
            ));
        }
        match &action.run {
            ActionRun::Tool { server, tool, .. } => {
                if let Some(refusal) = policy.refusal(server, tool) {
                    return Err(fault(refusal));
                }
            },
            ActionRun::Prompt { text } if text.trim().is_empty() => {
                return Err(McpError::invalid_params(
                    "a prompt action needs its text",
                    None,
                ));
            },
            ActionRun::Prompt { .. } => {},
        }
        out.retain(|a| a.id != action.id);
        out.push(action);
    }
    Ok(out)
}

pub(super) fn merge(existing: &mut Vec<Action>, proposed: &[Action]) {
    for action in proposed {
        match existing.iter_mut().find(|a| a.id == action.id) {
            Some(slot) => *slot = action.clone(),
            None => existing.push(action.clone()),
        }
    }
}

pub(super) async fn propose(
    t: &ArtifactsToolset,
    bearer: &str,
    ctx: &RequestContext,
    input: ActionsInput,
) -> Result<ProposedOutput, McpError> {
    let proposed = actions_of(&input.actions, &t.policy)?;
    let revised = revise::revise(t, bearer, ctx, &input.document_id, |kept| {
        merge(&mut kept.actions, &proposed);
        kept.undeclared = true;
    })
    .await?;
    Ok(ProposedOutput {
        document_id: revised.document,
        revision_id: revised.revision,
        needs_confirm: confirm_of(&revised.kept),
        proposed: revised.proposal.is_some(),
        proposal_id: revised.proposal,
        note: revised.note,
    })
}
