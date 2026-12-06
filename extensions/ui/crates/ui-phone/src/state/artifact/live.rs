//! The live requests of a kept artifact, the phone's way: a declare, a
//! connector's consent and a refresh queued for the fork's broker, an action
//! asked in the approval sheet, and that action run only as the sheet showed.

use systemprompt_artifact_wire::{self as wire, ActionRun};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_sections::artifact::{
    ActionKind, ArtifactAnswer, ArtifactRequest, ArtifactSay, Consent, LiveAction, LiveRefusal,
    answer,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::docks::PendingArtifactAction;

use super::super::PhoneState;
use super::ArtifactPhoneSay as Say;
use super::port::{call, context, island_of, live_refused};
use crate::live::artifact::ArtifactCall;
use crate::platform::HapticKind;

const DOCK_CALL: &str = "artifact:";

fn ask(s: &mut PhoneState, id: RowRef, title: String, action: &LiveAction) {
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
    let connector = s
        .artifacts
        .section
        .get(&id)
        .is_none_or(|a| a.look.kept.live.consent != Consent::Granted);
    s.artifacts.asking = Some(PendingArtifactAction {
        call: format!("{DOCK_CALL}{}:{}", id.0, action.id),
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
    });
    s.platform.haptic(HapticKind::Medium);
    let said = Say::SheetTitle.say(s.locale, &[("label", action.label.as_str())]);
    s.announcements.push(said);
}

// Why: what runs is exactly what the sheet showed; an island that holds
// something else sends nothing and the sheet says why, as the desktop's dock
// row.
fn run_action(s: &mut PhoneState, id: RowRef, document: String, action: String) {
    let shown = s
        .artifacts
        .asking
        .as_ref()
        .filter(|a| a.artifact == id && a.action == action)
        .map(|a| (a.server.clone(), a.tool.clone(), a.input.clone()));
    let Some((server, tool, input)) = shown else {
        return live_refused(s, id, LiveRefusal::Withheld);
    };
    let held = serde_json::from_str::<serde_json::Value>(&input);
    let same = s
        .artifacts
        .islands
        .get(&document)
        .and_then(|i| i.actions.iter().find(|a| a.id == action))
        .is_some_and(|a| match &a.run {
            ActionRun::Tool {
                server: sv,
                tool: tl,
                input: at,
            } => *sv == server && *tl == tool && held.as_ref().is_ok_and(|held| held == at),
            ActionRun::Prompt { .. } => false,
        });
    if !same {
        let reason = ArtifactSay::ActionChanged.text(s.locale).to_owned();
        if let Some(asking) = s.artifacts.asking.as_mut() {
            asking.refused = Some(reason);
        }
        s.platform.haptic(HapticKind::Refused);
        return answer(s, ArtifactAnswer::ActionChanged(id));
    }
    if let Some(asking) = s.artifacts.asking.as_mut() {
        asking.sending = true;
        asking.refused = None;
    }
    s.platform.haptic(HapticKind::Commit);
    let owned = context(s);
    call(
        s,
        ArtifactCall::Run {
            id,
            document,
            action,
            server,
            tool,
            input,
            context: owned,
        },
    );
}

pub(super) fn live(s: &mut PhoneState, request: ArtifactRequest) {
    let held = context(s);
    match request {
        ArtifactRequest::Declare { id, document } => {
            let found = island_of(s, &document).map(|i| wire::manifest(&i).to_string());
            match found {
                Some(capabilities) => call(
                    s,
                    ArtifactCall::Declare {
                        id,
                        document,
                        capabilities,
                        context: held,
                    },
                ),
                None => live_refused(s, id, LiveRefusal::Withheld),
            }
        },
        ArtifactRequest::Consent {
            id,
            document,
            server,
            allow,
        } => {
            call(
                s,
                ArtifactCall::Consent {
                    id,
                    document,
                    server,
                    allow,
                    context: held,
                },
            );
        },
        ArtifactRequest::Refresh { id, document } => {
            let found = island_of(s, &document)
                .and_then(|i| i.binding)
                .and_then(|b| serde_json::to_string(&b).ok());
            match found {
                Some(binding) => call(
                    s,
                    ArtifactCall::Refresh {
                        id,
                        document,
                        binding,
                        context: held,
                    },
                ),
                None => live_refused(s, id, LiveRefusal::Withheld),
            }
        },
        ArtifactRequest::AskAction { id, title, action } => ask(s, id, title, &action),
        ArtifactRequest::RunAction {
            id,
            document,
            action,
        } => run_action(s, id, document, action),
        _ => {},
    }
}
