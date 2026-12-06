//! Each Artifacts request carried out the phone's way: a read through the
//! conversation's documents, a page pushed, the clipboard, a chat line, a
//! broker call queued for the client, the approval sheet opened, or a
//! refusal with the reason the phone gives.

use systemprompt_artifact_wire as wire;
use systemprompt_identifiers::ContextId;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::toast::ToastSpec;
use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactAsked, ArtifactBody, ArtifactProblem, ArtifactRequest, KeepPhase,
    LiveRefusal, Value, answer, tell_text,
};
use systemprompt_ui_sections::row::RowRef;

use super::super::{Intent, PhoneState};
use super::{ArtifactPhoneSay as Say, kind_of};
use crate::live::artifact::{ArtifactCall, to_wire};
use crate::platform::HapticKind;
use crate::route::Screen;

fn refuse(s: &mut PhoneState, asked: ArtifactAsked, problem: ArtifactProblem) {
    s.platform.haptic(HapticKind::Refused);
    answer(s, ArtifactAnswer::Refused { asked, problem });
}

pub(super) fn live_refused(s: &mut PhoneState, id: RowRef, refusal: LiveRefusal) {
    s.platform.haptic(HapticKind::Refused);
    answer(s, ArtifactAnswer::LiveRefused { id, refusal });
}

pub(super) fn say_once(s: &mut PhoneState, said: Say) {
    let said = said.text(s.locale).to_owned();
    s.announcements.push(said.clone());
    s.overlay.toast(ToastSpec::new(Tone::Neutral, said));
}

pub(super) fn call(s: &mut PhoneState, call: ArtifactCall) {
    s.send(Intent::Artifacts(call));
}

fn shown(value: &Value) -> String {
    match value {
        Value::Text(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(on) => on.to_string(),
        Value::Empty => String::new(),
    }
}

// Why: the desktop sends a typed form submission to the session; the phone's
// chat carries text, so the answers go as the person's message, one field a
// line under the form's title.
fn submit_text(s: &PhoneState, id: &RowRef, values: &[(String, Value)]) -> String {
    let title = s.artifacts.section.get(id).map(|a| a.title.clone());
    let lines = values
        .iter()
        .map(|(key, value)| format!("{key}: {}", shown(value)));
    title
        .into_iter()
        .chain(lines)
        .collect::<Vec<_>>()
        .join("\n")
}

// Why: the open conversation's context, which the person owns; every
// live-page call names it.
pub(super) fn context(s: &PhoneState) -> Option<String> {
    s.artifacts.kept_for.as_ref().map(ToString::to_string)
}

pub(super) fn island_of(s: &PhoneState, document: &str) -> Option<wire::KeptArtifact> {
    s.artifacts.islands.get(document).cloned()
}

fn read(s: &mut PhoneState, conversation: RowRef) {
    let items = Vec::new();
    answer(
        s,
        ArtifactAnswer::Held {
            conversation,
            items,
        },
    );
    let refs = s.artifacts.refs.clone();
    for line in refs {
        let kind = kind_of(&line.kind);
        s.artifacts
            .section
            .note(line.id, line.title, kind, line.version);
    }
}

fn write(
    s: &mut PhoneState,
    id: RowRef,
    (base_version, title): (u32, Option<String>),
    body: &ArtifactBody,
) {
    let asked = ArtifactAsked::Write(id.clone());
    let kept = s
        .artifacts
        .section
        .get(&id)
        .and_then(|a| match &a.look.kept.phase {
            KeepPhase::Kept(kept) => Some(kept.clone()),
            _ => None,
        });
    let Some(kept) = kept else {
        return refuse(s, asked, ArtifactProblem::Withheld);
    };
    let (Some(base), Some(mut island)) = (kept.revision.clone(), island_of(s, &kept.document))
    else {
        return refuse(s, asked, ArtifactProblem::Unwritable);
    };
    if let Some(title) = title {
        island.title = title;
    }
    island.body = to_wire(body);
    if wire::validate(&island).is_err() {
        return refuse(s, asked, ArtifactProblem::Invalid);
    }
    let Ok(html) = wire::page(&island) else {
        return refuse(s, asked, ArtifactProblem::Unwritable);
    };
    s.artifacts
        .pending
        .insert(id.clone(), (island, base_version));
    let context = context(s);
    let document = kept.document;
    call(
        s,
        ArtifactCall::Write {
            id,
            document,
            base,
            html,
            context,
        },
    );
}

pub(super) fn request(s: &mut PhoneState, request: ArtifactRequest) {
    match request {
        ArtifactRequest::Read(conversation) => read(s, conversation),
        ArtifactRequest::ReadKept(conversation) => match ContextId::try_new(conversation.0) {
            Ok(context) => call(s, ArtifactCall::List(context)),
            Err(_) => refuse(s, ArtifactAsked::ReadKept, ArtifactProblem::Withheld),
        },
        ArtifactRequest::OpenInPane(id) | ArtifactRequest::Reveal(id) => {
            s.routes.push(Screen::Artifact(id.0));
        },
        ArtifactRequest::Copy { id, text } => {
            if !s.platform.copy_text(&text) {
                s.copying = Some(text);
            }
            s.platform.haptic(HapticKind::Light);
            answer(s, ArtifactAnswer::Copied(id));
        },
        ArtifactRequest::Submit { id, values, .. } => {
            let text = submit_text(s, &id, &values);
            s.send(Intent::ChatSend(text));
            s.platform.haptic(HapticKind::Commit);
            answer(s, ArtifactAnswer::Sent(id));
        },
        ArtifactRequest::Write {
            id,
            base_version,
            title,
            body,
        } => {
            write(s, id, (base_version, title), &body);
        },
        ArtifactRequest::Tell {
            id,
            title,
            version,
            notes,
        } => {
            let text = tell_text(s.locale, &title, version, &notes);
            s.send(Intent::ChatSend(text));
            answer(s, ArtifactAnswer::Told(id));
        },
        ArtifactRequest::Keep { id, .. } => {
            refuse(s, ArtifactAsked::Keep(id), ArtifactProblem::Withheld);
            say_once(s, Say::KeepHere);
        },
        ArtifactRequest::Pin { id, pinned } => {
            if let Some(art) = s.artifacts.section.items.get_mut(&id) {
                art.look.kept.pinned = !pinned;
            }
            refuse(s, ArtifactAsked::Keep(id), ArtifactProblem::Withheld);
            say_once(s, Say::PinHere);
        },
        ArtifactRequest::OpenInDrive { document, .. } => {
            s.routes.push(Screen::Document(document.clone()));
            s.open_document(document);
        },
        ArtifactRequest::Prompt { text, .. } => s.send(Intent::ChatSend(text)),
        request => super::live::live(s, request),
    }
}
