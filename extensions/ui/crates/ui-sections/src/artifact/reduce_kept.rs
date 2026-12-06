//! How keeping and the live side move: Keep, Pin, Open in Drive, the
//! declare line, the connector's consent, Refresh and action buttons. A
//! refresh replaces the body shown and never shelves a version or tells
//! the agent.

use super::body::ArtifactBody;
use super::intent::ArtifactIntent;
use super::kept::{ActionKind, Consent, Declared, Freshness, KeepPhase, LiveRefusal, Stamp};
use super::port::{ArtifactAnswer, ArtifactAsked, ArtifactRequest};
use super::problem::ArtifactProblem;
use super::state::{Artifact, ArtifactState, Load};
use crate::row::RowRef;

pub(super) fn step(state: &mut ArtifactState, intent: ArtifactIntent) -> Option<ArtifactRequest> {
    match intent {
        ArtifactIntent::Keep(id) => {
            let art = state.items.get_mut(&id)?;
            if art.look.kept.phase == KeepPhase::Keeping {
                return None;
            }
            let body = art.body.clone()?;
            if !matches!(art.look.kept.phase, KeepPhase::Kept(_)) {
                art.look.kept.phase = KeepPhase::Keeping;
            }
            Some(ArtifactRequest::Keep {
                id,
                title: art.title.clone(),
                version: art.version,
                body,
            })
        },
        ArtifactIntent::Pin(id) => pin(state.items.get_mut(&id)?, id, true),
        ArtifactIntent::Unpin(id) => pin(state.items.get_mut(&id)?, id, false),
        ArtifactIntent::OpenInDrive(id) => {
            let document = state.items.get(&id)?.look.kept.document()?.to_owned();
            Some(ArtifactRequest::OpenInDrive { id, document })
        },
        ArtifactIntent::Refresh(id) => refresh(state.items.get_mut(&id)?, id),
        ArtifactIntent::ConfirmDeclare(id) => {
            let art = state.items.get_mut(&id)?;
            let document = art.look.kept.document()?.to_owned();
            let source = art.look.kept.live.source.as_mut()?;
            if matches!(source.declared, Declared::Declaring | Declared::Confirmed) {
                return None;
            }
            source.declared = Declared::Declaring;
            Some(ArtifactRequest::Declare { id, document })
        },
        ArtifactIntent::AllowConnector(id) => consent(state.items.get_mut(&id)?, id, true),
        ArtifactIntent::DenyConnector(id) => consent(state.items.get_mut(&id)?, id, false),
        ArtifactIntent::RunAction { id, action } => run(state.items.get_mut(&id)?, id, &action),
        ArtifactIntent::ActionDecided { id, action, allow } => {
            let art = state.items.get_mut(&id)?;
            let live = &mut art.look.kept.live;
            if live.asking.as_deref() != Some(action.as_str()) {
                return None;
            }
            if !allow {
                live.asking = None;
                return None;
            }
            let Some(document) = art.look.kept.document().map(str::to_owned) else {
                let live = &mut art.look.kept.live;
                live.asking = None;
                live.refused = Some(LiveRefusal::Withheld);
                return None;
            };
            art.look.kept.live.running = Some(action.clone());
            Some(ArtifactRequest::RunAction {
                id,
                document,
                action,
            })
        },
        ArtifactIntent::DismissLiveProblem(id) => {
            let live = &mut state.items.get_mut(&id)?.look.kept.live;
            live.refused = None;
            if live.fresh == Freshness::Failed {
                live.fresh = if live.stamp.is_some() {
                    Freshness::Stale
                } else {
                    Freshness::Never
                };
            }
            None
        },
        _ => None,
    }
}

fn pin(art: &mut Artifact, id: RowRef, pinned: bool) -> Option<ArtifactRequest> {
    art.look.kept.document()?;
    art.look.kept.pinned = pinned;
    Some(ArtifactRequest::Pin { id, pinned })
}

fn refresh(art: &mut Artifact, id: RowRef) -> Option<ArtifactRequest> {
    let document = art.look.kept.document()?.to_owned();
    let live = &mut art.look.kept.live;
    if live.source.as_ref()?.declared != Declared::Confirmed || live.fresh == Freshness::Refreshing
    {
        return None;
    }
    if live.consent != Consent::Granted {
        live.consent = Consent::Asking;
        live.wanted = true;
        return None;
    }
    live.fresh = Freshness::Refreshing;
    live.refused = None;
    Some(ArtifactRequest::Refresh { id, document })
}

fn consent(art: &mut Artifact, id: RowRef, allow: bool) -> Option<ArtifactRequest> {
    let document = art.look.kept.document()?.to_owned();
    let live = &mut art.look.kept.live;
    let server = live.source.as_ref()?.server.clone();
    live.consent = if allow {
        Consent::Granted
    } else {
        Consent::Denied
    };
    if !allow {
        live.wanted = false;
    }
    Some(ArtifactRequest::Consent {
        id,
        document,
        server,
        allow,
    })
}

fn run(art: &mut Artifact, id: RowRef, action: &str) -> Option<ArtifactRequest> {
    let live = &mut art.look.kept.live;
    if live.asking.is_some() || live.running.is_some() {
        return None;
    }
    let found = live.actions.iter().find(|held| held.id == action)?.clone();
    if let ActionKind::Prompt { text } = &found.kind {
        return Some(ArtifactRequest::Prompt {
            id,
            text: text.clone(),
        });
    }
    live.asking = Some(found.id.clone());
    Some(ArtifactRequest::AskAction {
        id,
        title: art.title.clone(),
        action: found,
    })
}

pub(super) fn answer(state: &mut ArtifactState, answer: ArtifactAnswer) -> Option<ArtifactRequest> {
    match answer {
        ArtifactAnswer::KeptListed {
            conversation,
            items,
        } => {
            if state.conversation.as_ref() != Some(&conversation) {
                return None;
            }
            for item in items {
                state.hold_kept(item);
            }
            state.kept_load = Load::Ready;
            None
        },
        ArtifactAnswer::Kept { id, kept } => {
            state.items.get_mut(&id)?.look.kept.phase = KeepPhase::Kept(kept);
            None
        },
        ArtifactAnswer::LiveRead {
            id,
            source,
            consent,
            actions,
        } => {
            let live = &mut state.items.get_mut(&id)?.look.kept.live;
            live.source = source;
            live.consent = consent;
            live.actions = actions;
            None
        },
        ArtifactAnswer::Declared(id) => {
            let live = &mut state.items.get_mut(&id)?.look.kept.live;
            live.source.as_mut()?.declared = Declared::Confirmed;
            if live.consent == Consent::Unknown {
                live.consent = Consent::Asking;
            }
            None
        },
        ArtifactAnswer::Consented { id, granted } => {
            consented(state.items.get_mut(&id)?, id, granted)
        },
        ArtifactAnswer::Refreshed {
            id,
            body,
            stamp,
            missing,
        } => {
            refreshed(state.items.get_mut(&id)?, body, stamp, missing);
            None
        },
        ArtifactAnswer::Aged(id) => {
            let live = &mut state.items.get_mut(&id)?.look.kept.live;
            if live.fresh == Freshness::Fresh {
                live.fresh = Freshness::Stale;
            }
            None
        },
        ArtifactAnswer::ActionRan { id, .. } => {
            let live = &mut state.items.get_mut(&id)?.look.kept.live;
            live.running = None;
            live.asking = None;
            None
        },
        ArtifactAnswer::ActionChanged(id) => {
            state.items.get_mut(&id)?.look.kept.live.running = None;
            None
        },
        ArtifactAnswer::LiveRefused { id, refusal } => {
            refuse_live(state.items.get_mut(&id)?, refusal);
            None
        },
        _ => None,
    }
}

fn consented(art: &mut Artifact, id: RowRef, granted: bool) -> Option<ArtifactRequest> {
    let live = &mut art.look.kept.live;
    live.consent = if granted {
        Consent::Granted
    } else {
        Consent::Denied
    };
    let wanted = std::mem::take(&mut live.wanted);
    if granted && wanted {
        refresh(art, id)
    } else {
        None
    }
}

fn refreshed(art: &mut Artifact, body: ArtifactBody, stamp: Stamp, missing: Vec<String>) {
    art.kind = body.kind();
    art.body = Some(body);
    let live = &mut art.look.kept.live;
    live.stamp = Some(stamp);
    live.fresh = Freshness::Fresh;
    live.missing = missing;
    live.refused = None;
}

fn refuse_live(art: &mut Artifact, refusal: LiveRefusal) {
    let live = &mut art.look.kept.live;
    live.refused = Some(refusal);
    if live.fresh == Freshness::Refreshing {
        live.fresh = Freshness::Failed;
    }
    live.running = None;
    live.asking = None;
    live.wanted = false;
    if let Some(source) = live.source.as_mut()
        && (refusal == LiveRefusal::NotDeclared || source.declared == Declared::Declaring)
    {
        source.declared = Declared::Proposed;
    }
}

pub(super) fn refused(
    state: &mut ArtifactState,
    asked: ArtifactAsked,
    problem: ArtifactProblem,
) -> Option<ArtifactRequest> {
    match asked {
        ArtifactAsked::ReadKept => state.kept_load = Load::Failed(problem),
        ArtifactAsked::Keep(id) => {
            let kept = &mut state.items.get_mut(&id)?.look.kept;
            if !matches!(kept.phase, KeepPhase::Kept(_)) {
                kept.phase = KeepPhase::Failed(problem);
            }
        },
        ArtifactAsked::Live(id) => {
            let refusal = match problem {
                ArtifactProblem::Withheld => LiveRefusal::Withheld,
                _ => LiveRefusal::Failed,
            };
            refuse_live(state.items.get_mut(&id)?, refusal);
        },
        _ => {},
    }
    None
}
