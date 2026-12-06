//! How the Artifacts section moves: an intent or an answer in, the state
//! moved and at most one request out. No clock, no I/O.

use super::body::ArtifactBody;
use super::intent::ArtifactIntent;
use super::port::{ArtifactAnswer, ArtifactAsked, ArtifactPort, ArtifactRequest};
use super::shown::{next_sort, shown_rows, table_text};
use super::state::{Load, Submit};
use super::{reduce_edit, reduce_kept};
use crate::row::RowRef;

pub fn enter<P: ArtifactPort>(port: &mut P, conversation: RowRef) {
    let state = port.artifacts();
    if state.conversation.as_ref() != Some(&conversation) {
        state.reset(Some(conversation.clone()));
    }
    state.load = Load::Loading;
    state.kept_load = Load::Loading;
    port.request(ArtifactRequest::Read(conversation.clone()));
    port.request(ArtifactRequest::ReadKept(conversation));
}

pub fn dispatch<P: ArtifactPort>(port: &mut P, intent: ArtifactIntent) {
    if let Some(id) = concerns(&intent)
        && let Some(art) = port.artifacts().items.get_mut(id)
    {
        art.look.copied = false;
    }
    let request = step(port, intent);
    if let Some(request) = request {
        port.request(request);
    }
}

const fn concerns(intent: &ArtifactIntent) -> Option<&RowRef> {
    match intent {
        ArtifactIntent::Toggle(id)
        | ArtifactIntent::OpenInPane(id)
        | ArtifactIntent::Copy(id)
        | ArtifactIntent::ClearFilter(id)
        | ArtifactIntent::Submit(id)
        | ArtifactIntent::ShowFromList(id)
        | ArtifactIntent::SortBy { id, .. }
        | ArtifactIntent::Filter { id, .. }
        | ArtifactIntent::SetField { id, .. }
        | ArtifactIntent::BeginEdit { id, .. }
        | ArtifactIntent::CancelEdit(id)
        | ArtifactIntent::Edit { id, .. }
        | ArtifactIntent::OpenVersions(id)
        | ArtifactIntent::CloseVersions(id)
        | ArtifactIntent::PreviewVersion { id, .. }
        | ArtifactIntent::DismissEditProblem(id)
        | ArtifactIntent::Keep(id)
        | ArtifactIntent::Pin(id)
        | ArtifactIntent::Unpin(id)
        | ArtifactIntent::OpenInDrive(id)
        | ArtifactIntent::Refresh(id)
        | ArtifactIntent::ConfirmDeclare(id)
        | ArtifactIntent::DeclineDeclare(id)
        | ArtifactIntent::AllowConnector(id)
        | ArtifactIntent::DenyConnector(id)
        | ArtifactIntent::RunAction { id, .. }
        | ArtifactIntent::ActionDecided { id, .. }
        | ArtifactIntent::DismissLiveProblem(id) => Some(id),
        ArtifactIntent::ToggleList | ArtifactIntent::CloseList | ArtifactIntent::Retry => None,
    }
}

fn step<P: ArtifactPort>(port: &mut P, intent: ArtifactIntent) -> Option<ArtifactRequest> {
    let state = port.artifacts();
    match intent {
        ArtifactIntent::Toggle(id) => {
            let art = state.items.get_mut(&id)?;
            art.look.expanded = !art.look.expanded;
            None
        },
        ArtifactIntent::SortBy { id, column } => {
            let art = state.items.get_mut(&id)?;
            art.look.sort = next_sort(art.look.sort.as_ref(), &column);
            None
        },
        ArtifactIntent::Filter { id, text } => {
            state.items.get_mut(&id)?.look.filter = text;
            None
        },
        ArtifactIntent::ClearFilter(id) => {
            state.items.get_mut(&id)?.look.filter.clear();
            None
        },
        ArtifactIntent::SetField { id, key, value } => {
            set_field(&mut state.items.get_mut(&id)?.look, key, value);
            None
        },
        ArtifactIntent::Copy(id) => copy(state.items.get(&id)?, id),
        ArtifactIntent::Submit(id) => submit(state.items.get_mut(&id)?, &mut state.problem, id),
        ArtifactIntent::OpenInPane(id) => Some(ArtifactRequest::OpenInPane(id)),
        ArtifactIntent::ToggleList => {
            state.list_open = !state.list_open;
            None
        },
        ArtifactIntent::CloseList => {
            state.list_open = false;
            None
        },
        ArtifactIntent::ShowFromList(id) => {
            state.list_open = false;
            if let Some(art) = state.items.get_mut(&id) {
                art.look.expanded = true;
            }
            Some(ArtifactRequest::Reveal(id))
        },
        edit @ (ArtifactIntent::BeginEdit { .. }
        | ArtifactIntent::CancelEdit(_)
        | ArtifactIntent::Edit { .. }
        | ArtifactIntent::OpenVersions(_)
        | ArtifactIntent::CloseVersions(_)
        | ArtifactIntent::PreviewVersion { .. }
        | ArtifactIntent::DismissEditProblem(_)) => reduce_edit::step(state, edit),
        kept @ (ArtifactIntent::Keep(_)
        | ArtifactIntent::Pin(_)
        | ArtifactIntent::Unpin(_)
        | ArtifactIntent::OpenInDrive(_)
        | ArtifactIntent::Refresh(_)
        | ArtifactIntent::ConfirmDeclare(_)
        | ArtifactIntent::DeclineDeclare(_)
        | ArtifactIntent::AllowConnector(_)
        | ArtifactIntent::DenyConnector(_)
        | ArtifactIntent::RunAction { .. }
        | ArtifactIntent::ActionDecided { .. }
        | ArtifactIntent::DismissLiveProblem(_)) => reduce_kept::step(state, kept),
        ArtifactIntent::Retry => {
            let conversation = state.conversation.clone()?;
            state.load = Load::Loading;
            state.problem = None;
            Some(ArtifactRequest::Read(conversation))
        },
    }
}

fn set_field(look: &mut super::state::ArtifactLook, key: String, value: super::body::Value) {
    match look.draft.iter_mut().find(|(held, _)| *held == key) {
        Some(slot) => slot.1 = value,
        None => look.draft.push((key, value)),
    }
    if look.submit != Submit::Sending {
        look.submit = Submit::Idle;
    }
}

fn copy(art: &super::state::Artifact, id: RowRef) -> Option<ArtifactRequest> {
    let Some(ArtifactBody::Table { columns, rows }) = &art.body else {
        return None;
    };
    let text = table_text(columns, &shown_rows(columns, rows, &art.look));
    Some(ArtifactRequest::Copy { id, text })
}

fn submit(
    art: &mut super::state::Artifact,
    problem: &mut Option<super::problem::ArtifactProblem>,
    id: RowRef,
) -> Option<ArtifactRequest> {
    if art.look.submit == Submit::Sending {
        return None;
    }
    let Some(ArtifactBody::Form { fields, .. }) = &art.body else {
        return None;
    };
    let draft = &art.look.draft;
    let missing = fields.iter().any(|field| {
        field.required
            && draft
                .iter()
                .find(|(key, _)| *key == field.key)
                .is_none_or(|(_, v)| v.is_empty())
    });
    *problem = None;
    if missing {
        return None;
    }
    art.look.submit = Submit::Sending;
    Some(ArtifactRequest::Submit {
        id,
        version: art.version,
        values: draft.clone(),
    })
}

pub fn answer<P: ArtifactPort>(port: &mut P, answer: ArtifactAnswer) {
    let state = port.artifacts();
    match answer {
        ArtifactAnswer::Held {
            conversation,
            items,
        } => {
            if state.conversation.as_ref() != Some(&conversation) {
                state.reset(Some(conversation));
            }
            for (id, title, version, body) in items {
                state.hold(id, title, version, body);
            }
            state.load = Load::Ready;
        },
        ArtifactAnswer::Changed {
            id,
            title,
            version,
            body,
        } => state.hold(id, title, version, body),
        ArtifactAnswer::Removed(id) => state.forget(&id),
        ArtifactAnswer::Copied(id) => {
            if let Some(art) = state.items.get_mut(&id) {
                art.look.copied = true;
            }
        },
        ArtifactAnswer::Sent(id) => {
            if let Some(art) = state.items.get_mut(&id) {
                art.look.submit = Submit::Sent;
                art.look.draft.clear();
            }
        },
        edit @ (ArtifactAnswer::Written { .. }
        | ArtifactAnswer::WriteRefused { .. }
        | ArtifactAnswer::Told(_)) => {
            if let Some(request) = reduce_edit::answer(state, edit) {
                port.request(request);
            }
        },
        kept @ (ArtifactAnswer::KeptListed { .. }
        | ArtifactAnswer::Kept { .. }
        | ArtifactAnswer::LiveRead { .. }
        | ArtifactAnswer::Declared(_)
        | ArtifactAnswer::Consented { .. }
        | ArtifactAnswer::Refreshed { .. }
        | ArtifactAnswer::Aged(_)
        | ArtifactAnswer::ActionRan { .. }
        | ArtifactAnswer::ActionChanged(_)
        | ArtifactAnswer::LiveRefused { .. }) => {
            if let Some(request) = reduce_kept::answer(state, kept) {
                port.request(request);
            }
        },
        ArtifactAnswer::Refused {
            asked:
                asked @ (ArtifactAsked::ReadKept | ArtifactAsked::Keep(_) | ArtifactAsked::Live(_)),
            problem,
        } => {
            if let Some(request) = reduce_kept::refused(state, asked, problem) {
                port.request(request);
            }
        },
        ArtifactAnswer::Refused {
            asked: asked @ (ArtifactAsked::Write(_) | ArtifactAsked::Tell(_)),
            problem,
        } => {
            if let Some(request) = reduce_edit::refused(state, asked, problem) {
                port.request(request);
            }
        },
        ArtifactAnswer::Refused { asked, problem } => refused(state, asked, problem),
    }
}

fn refused(
    state: &mut super::state::ArtifactState,
    asked: ArtifactAsked,
    problem: super::problem::ArtifactProblem,
) {
    match asked {
        ArtifactAsked::Submit(id) => {
            if let Some(art) = state.items.get_mut(&id) {
                art.look.submit = Submit::Failed;
            }
        },
        ArtifactAsked::Read => state.load = Load::Failed(problem),
        ArtifactAsked::Open
        | ArtifactAsked::Copy
        | ArtifactAsked::Write(_)
        | ArtifactAsked::Tell(_)
        | ArtifactAsked::ReadKept
        | ArtifactAsked::Keep(_)
        | ArtifactAsked::Live(_) => {},
    }
    state.problem = Some(problem);
}
