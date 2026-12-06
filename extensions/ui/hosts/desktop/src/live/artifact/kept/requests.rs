//! The kept and live requests the artifact section hands the host, each
//! turned into one job for the tokio side, a dock request, or a chat message.
//! A request this window cannot serve is answered withheld.

use std::path::Path;

use systemprompt_artifact_wire::ActionRun;
use systemprompt_models::documents::live_pages::Capabilities;
use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactAsked, ArtifactBody, ArtifactIntent, ArtifactProblem, ArtifactRequest,
    ArtifactSay, LiveRefusal, answer,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};

use super::super::super::work::work;
use super::super::super::{Effect, LiveApp};
use super::super::port::{Port, dispatch_artifact};
use super::chat::{pin, prompt};
use super::{
    DOC_ROW, KeepJob, KeepPlace, KeptEffect, KeptRecord, ListJob, LiveJob, LiveStep, convert_back,
};

const CHATS: &str = "Chats";
const SHORT_ID: usize = 8;

pub(super) fn live_refused(app: &mut LiveApp, id: RowRef, refusal: LiveRefusal) {
    answer(&mut Port(app), ArtifactAnswer::LiveRefused { id, refusal });
}

pub(super) fn session_id(app: &LiveApp) -> Option<String> {
    app.current().map(ToString::to_string)
}

fn base_name(path: &Path) -> Option<String> {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.trim().is_empty())
}

fn place(app: &LiveApp, session: &str) -> KeepPlace {
    let open = app.open.as_ref().and_then(|o| o.session.as_ref());
    let project = open
        .and_then(|s| base_name(&s.directory))
        .or_else(|| app.project.as_deref().and_then(base_name))
        .unwrap_or_else(|| CHATS.to_owned());
    let conversation = open
        .map(|s| s.title.trim().to_owned())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| session.chars().take(SHORT_ID).collect());
    KeepPlace {
        project,
        conversation,
        context: app.kept.book.chat(session).and_then(|c| c.context.clone()),
    }
}

fn record_for(app: &LiveApp, session: &str, id: &RowRef) -> Option<KeptRecord> {
    let chat = app.kept.book.chat(session)?;
    id.0.strip_prefix(DOC_ROW).map_or_else(
        || chat.by_artifact(&id.0).cloned(),
        |doc| chat.by_document(doc).cloned(),
    )
}

pub(super) fn save(app: &mut LiveApp) {
    app.push(Effect::Kept(super::KeptFx(KeptEffect::Save(
        app.kept.book.clone(),
    ))));
}

pub(super) fn list(app: &mut LiveApp, session: String) {
    if !app.kept.loaded {
        app.kept.pending_list = Some(session);
        app.push(Effect::Kept(super::KeptFx(KeptEffect::LoadBook)));
        return;
    }
    super::scan::scan_transcript(app);
    app.kept.auto.clear();
    let chat = app.kept.book.chat(&session).cloned().unwrap_or_default();
    app.push(Effect::Kept(super::KeptFx(KeptEffect::List(ListJob {
        documents: chat.items.iter().map(|r| r.document.clone()).collect(),
        context: chat.context,
        session,
    }))));
}

fn keep(
    app: &mut LiveApp,
    id: RowRef,
    (title, version): (String, u32),
    body: &ArtifactBody,
    write_version: Option<u32>,
) {
    let Some(session) = session_id(app) else {
        answer(
            &mut Port(app),
            ArtifactAnswer::Refused {
                asked: ArtifactAsked::Keep(id),
                problem: ArtifactProblem::Withheld,
            },
        );
        return;
    };
    let existing = record_for(app, &session, &id);
    let island = existing
        .as_ref()
        .and_then(|r| app.kept.islands.get(&r.document).cloned());
    let artifact = (!id.0.starts_with(DOC_ROW)).then(|| id.0.clone());
    let job = KeepJob {
        place: place(app, &session),
        body: convert_back::to_wire(body),
        row: id,
        session,
        title,
        version,
        existing,
        island,
        artifact,
        write_version,
    };
    app.push(Effect::Kept(super::KeptFx(KeptEffect::Keep(Box::new(job)))));
}

pub(super) fn chat_context(app: &LiveApp) -> Option<String> {
    let session = session_id(app)?;
    app.kept.book.chat(&session).and_then(|c| c.context.clone())
}

pub(super) fn context_name(app: &LiveApp) -> String {
    ArtifactSay::KeptContext.text(app.locale).to_owned()
}

fn live(app: &mut LiveApp, row: RowRef, document: String, step: LiveStep) {
    let context = chat_context(app);
    let context_name = context_name(app);
    app.push(Effect::Kept(super::KeptFx(KeptEffect::Live(Box::new(
        LiveJob {
            row,
            document,
            context,
            context_name,
            step,
        },
    )))));
}

fn island_step(
    app: &mut LiveApp,
    id: RowRef,
    document: String,
    make: impl FnOnce(&systemprompt_artifact_wire::KeptArtifact) -> Option<LiveStep>,
) {
    let step = app.kept.islands.get(&document).and_then(make);
    match step {
        Some(step) => live(app, id, document, step),
        None => live_refused(app, id, LiveRefusal::Withheld),
    }
}

pub(crate) fn request(app: &mut LiveApp, request: ArtifactRequest) {
    match request {
        ArtifactRequest::ReadKept(conversation) => match session_id(app) {
            Some(session) if session == conversation.0 => list(app, session),
            _ => answer(
                &mut Port(app),
                ArtifactAnswer::Refused {
                    asked: ArtifactAsked::ReadKept,
                    problem: ArtifactProblem::Withheld,
                },
            ),
        },
        ArtifactRequest::Keep {
            id,
            title,
            version,
            body,
        } => keep(app, id, (title, version), &body, None),
        ArtifactRequest::Pin { id, pinned } => pin(app, &id, pinned),
        ArtifactRequest::OpenInDrive { id, document } => open_in_drive(app, &id, document),
        ArtifactRequest::Declare { id, document } => island_step(app, id, document, |island| {
            serde_json::from_value::<Capabilities>(systemprompt_artifact_wire::manifest(island))
                .ok()
                .map(LiveStep::Declare)
        }),
        ArtifactRequest::Consent {
            id,
            document,
            server,
            allow,
        } => live(app, id, document, LiveStep::Consent { server, allow }),
        ArtifactRequest::Refresh { id, document } => island_step(app, id, document, |island| {
            island.binding.clone().map(LiveStep::Refresh)
        }),
        ArtifactRequest::AskAction { id, title, action } => {
            super::dock::push(app, id, title, &action);
        },
        ArtifactRequest::RunAction {
            id,
            document,
            action,
        } => run_action(app, id, document, &action),
        ArtifactRequest::Prompt { text, .. } => prompt(app, text),
        _ => {},
    }
}

fn open_in_drive(app: &mut LiveApp, id: &RowRef, document: String) {
    let title = app
        .transcript
        .artifacts
        .get(id)
        .map_or_else(|| document.clone(), |a| a.title.clone());
    work(
        app,
        WorkIntent::Open(WorkSubject::Document {
            id: document,
            title,
        }),
    );
}

// Why: what runs is exactly what the dock row showed; an island that no
// longer holds it sends nothing and the row asks again with the reason.
fn run_action(app: &mut LiveApp, id: RowRef, document: String, action: &str) {
    let call = super::dock_call(&id, action);
    let Some((server, tool, shown)) = app
        .dock
        .artifact_action(&call)
        .map(|a| (a.server.clone(), a.tool.clone(), a.input.clone()))
    else {
        live_refused(app, id, LiveRefusal::Withheld);
        return;
    };
    // Why: discard-ok: a shown input that is not JSON compares as none.
    let input = serde_json::from_str::<serde_json::Value>(&shown).ok();
    let same = app
        .kept
        .islands
        .get(&document)
        .and_then(|i| i.actions.iter().find(|a| a.id == *action))
        .is_some_and(|a| match &a.run {
            ActionRun::Tool {
                server: s,
                tool: t,
                input: held,
            } => *s == server && *t == tool && Some(held) == input.as_ref(),
            ActionRun::Prompt { .. } => false,
        });
    let (true, Some(input)) = (same, input) else {
        let reason = ArtifactSay::ActionChanged.text(app.locale).to_owned();
        app.dock.refuse(&call, reason);
        app.sync_dock();
        answer(&mut Port(app), ArtifactAnswer::ActionChanged(id));
        return;
    };
    app.kept.running.insert(id.clone(), call);
    let step = LiveStep::Action {
        action: action.to_owned(),
        server,
        tool,
        input,
    };
    live(app, id, document, step);
}

// Why: a landed edit of a kept artifact rewrites its kept copy.
pub(crate) fn after_written(app: &mut LiveApp, row: &RowRef) {
    let kept = app
        .transcript
        .artifacts
        .get(row)
        .is_some_and(|a| a.look.kept.document().is_some());
    if kept {
        dispatch_artifact(app, ArtifactIntent::Keep(row.clone()));
    }
}

// Why: a document row has no session artifact; its edit is the document's
// own rewrite, answered as a write when it lands.
pub(crate) fn write_doc(app: &mut LiveApp, request: ArtifactRequest) {
    if let ArtifactRequest::Write {
        id,
        base_version,
        title,
        body,
    } = request
    {
        let title = title
            .or_else(|| app.transcript.artifacts.get(&id).map(|a| a.title.clone()))
            .unwrap_or_default();
        keep(
            app,
            id,
            (title, base_version),
            &body,
            Some(base_version + 1),
        );
    }
}
