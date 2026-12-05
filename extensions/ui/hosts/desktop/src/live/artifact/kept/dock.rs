//! An action button's tool call asked in the conversation's dock, outside the
//! artifact's block: Allow sends the decision to the section, which runs it;
//! Deny or Escape declines. The dock never approves on Enter and starts its
//! focus on Deny; both are the dock's own rules.

use systemprompt_ui_sections::artifact::{ActionKind, ArtifactIntent, Consent, LiveAction};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::docks::{DockIntent, PendingArtifactAction, artifact_action_deny_key};

use super::super::super::{Effect, LiveApp};
use super::super::port::dispatch_artifact;
use super::{DOCK_CALL, dock_call};

pub(super) fn push(app: &mut LiveApp, id: RowRef, title: String, action: &LiveAction) {
    let ActionKind::Tool {
        server,
        server_name,
        tool,
        summary,
        input,
    } = &action.kind
    else {
        return;
    };
    let connector = app
        .transcript
        .artifacts
        .get(&id)
        .is_none_or(|a| a.look.kept.live.consent != Consent::Granted);
    let call = dock_call(&id, &action.id);
    let deny = artifact_action_deny_key(&call);
    let pending = PendingArtifactAction {
        call,
        artifact: id,
        action: action.id.clone(),
        artifact_title: title,
        label: action.label.clone(),
        server: server.clone(),
        server_name: server_name.clone(),
        tool: tool.clone(),
        summary: summary.clone(),
        input: input.clone(),
        connector,
        sending: false,
        refused: None,
    };
    if app.dock.push_artifact_action(pending) {
        app.sync_dock();
        app.push(Effect::FocusReason(deny));
    }
}

// Why: true when the intent named an artifact action, so the approvals'
// handling never sees it.
pub(crate) fn dock(app: &mut LiveApp, intent: &DockIntent) -> bool {
    let (call, allow) = match intent {
        DockIntent::Approve(RowRef(call)) => (call, true),
        DockIntent::Deny {
            row: RowRef(call), ..
        } => (call, false),
        _ => return false,
    };
    if !call.starts_with(DOCK_CALL) {
        return false;
    }
    let Some(entry) = app.dock.artifact_action(call).cloned() else {
        return true;
    };
    if allow && entry.sending {
        return true;
    }
    app.dock.apply(intent);
    dispatch_artifact(
        app,
        ArtifactIntent::ActionDecided {
            id: entry.artifact,
            action: entry.action,
            allow,
        },
    );
    app.sync_dock();
    true
}

// Why: a run that ended, landed or refused, leaves the dock; the block says
// how it went.
pub(super) fn settle(app: &mut LiveApp, row: &RowRef) {
    if let Some(call) = app.kept.running.remove(row) {
        app.dock.apply(&DockIntent::Deny {
            row: RowRef(call),
            feedback: None,
        });
        app.sync_dock();
    }
}
