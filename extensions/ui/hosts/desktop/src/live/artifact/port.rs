//! The artifact section's port over the live window: the section's state is
//! the transcript's own, a read goes through the working pane's store read,
//! Open in pane opens the pane's artifact subject, Copy reaches the clipboard
//! and Submit sends core's typed form submission to the open session.
//!
//! The working pane holds its own artifacts; every hold, removal and reset it
//! takes in is mirrored here, and the transcript's artifact parts note their
//! reference so a block shows its head before the store read lands.

use systemprompt_engine::store::SessionId;
use systemprompt_identifiers::ArtifactId;
use systemprompt_models::session::run::Delivery;
use systemprompt_models::session::{self as stored, Artifact};
use systemprompt_ui_screens::build::composer::Submission;
use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactAsked, ArtifactIntent, ArtifactPort, ArtifactProblem, ArtifactRequest,
    ArtifactState, Value, answer, dispatch,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowKind;

use super::super::effect::Outgoing;
use super::super::work::{WorkEffect, work};
use super::super::{Effect, LiveApp};
use super::convert;

pub(super) struct Port<'a>(pub(super) &'a mut LiveApp);

fn refuse(app: &mut LiveApp, asked: ArtifactAsked, problem: ArtifactProblem) {
    answer(&mut Port(app), ArtifactAnswer::Refused { asked, problem });
}

fn read(app: &mut LiveApp, conversation: &RowRef) {
    let Some(session) = app.current().cloned() else {
        refuse(app, ArtifactAsked::Read, ArtifactProblem::Withheld);
        return;
    };
    if session.to_string() != conversation.0 {
        refuse(app, ArtifactAsked::Read, ArtifactProblem::Withheld);
        return;
    }
    app.push(Effect::Work(WorkEffect::LoadArtifacts(session)));
}

fn open_in_pane(app: &mut LiveApp, id: RowRef) {
    let title = app
        .transcript
        .artifacts
        .get(&id)
        .map_or_else(|| id.0.clone(), |a| a.title.clone());
    work(
        app,
        WorkIntent::Open(WorkSubject::Artifact { id: id.0, title }),
    );
}

// Why: the same send the pane's form makes; a form answered against an older
// version than the store holds is refused as stale before it leaves.
fn submit(app: &mut LiveApp, id: RowRef, version: u32, values: &[(String, Value)]) {
    let asked = ArtifactAsked::Submit(id.clone());
    let Some(session) = app.current().cloned() else {
        refuse(app, asked, ArtifactProblem::Withheld);
        return;
    };
    if app
        .work
        .artifacts
        .get(&id.0)
        .is_some_and(|v| v.version != version)
    {
        refuse(app, asked, ArtifactProblem::Stale);
        return;
    }
    let directory = app
        .open
        .as_ref()
        .and_then(|o| o.session.as_ref())
        .map(|s| s.directory.clone())
        .or_else(|| app.project.clone());
    let Some(directory) = directory else {
        app.push(Effect::ChooseProject);
        refuse(app, asked, ArtifactProblem::NotSent);
        return;
    };
    let form = stored::FormSubmission {
        artifact_id: ArtifactId::new(id.0.clone()),
        version,
        values: convert::values(values),
    };
    let outgoing = Outgoing {
        submission: Submission::form(form, Delivery::default()),
        model: app.model.clone(),
        effort: None,
    };
    app.push(Effect::Work(WorkEffect::SubmitForm {
        artifact: id.0,
        session,
        directory,
        outgoing,
    }));
}

impl ArtifactPort for Port<'_> {
    fn artifacts(&mut self) -> &mut ArtifactState {
        &mut self.0.transcript.artifacts
    }

    fn request(&mut self, request: ArtifactRequest) {
        match request {
            ArtifactRequest::Read(conversation) => read(self.0, &conversation),
            ArtifactRequest::OpenInPane(id) => open_in_pane(self.0, id),
            ArtifactRequest::Copy { id, text } => {
                self.0.push(Effect::Copy(text));
                answer(self, ArtifactAnswer::Copied(id));
            },
            ArtifactRequest::Submit {
                id,
                version,
                values,
            } => submit(self.0, id, version, &values),
            request @ ArtifactRequest::Write { .. } => super::write::request(self.0, request),
            request @ (ArtifactRequest::Keep { .. }
            | ArtifactRequest::Pin { .. }
            | ArtifactRequest::OpenInDrive { .. }
            | ArtifactRequest::Declare { .. }
            | ArtifactRequest::Consent { .. }
            | ArtifactRequest::Refresh { .. }
            | ArtifactRequest::AskAction { .. }
            | ArtifactRequest::RunAction { .. }
            | ArtifactRequest::Prompt { .. }
            | ArtifactRequest::ReadKept(_)) => super::kept::request(self.0, request),
            ArtifactRequest::Tell {
                id,
                title,
                version,
                notes,
            } => super::tell::tell(self.0, id, &title, version, &notes),
            ArtifactRequest::Reveal(id) => super::reveal::reveal(self.0, &id),
        }
    }
}

pub(crate) fn dispatch_artifact(app: &mut LiveApp, intent: ArtifactIntent) {
    super::super::intents::pressed("artifact-inline", &intent);
    dispatch(&mut Port(app), intent);
}

pub(crate) fn mirror_hold(app: &mut LiveApp, artifact: &Artifact) {
    answer(
        &mut Port(app),
        ArtifactAnswer::Changed {
            id: RowRef(artifact.id.as_str().to_owned()),
            title: artifact.title.clone(),
            version: artifact.version,
            body: convert::body(&artifact.body),
        },
    );
}

pub(crate) fn mirror_held(app: &mut LiveApp, session: &SessionId, artifacts: &[Artifact]) {
    let items = artifacts
        .iter()
        .map(|a| {
            (
                RowRef(a.id.as_str().to_owned()),
                a.title.clone(),
                a.version,
                convert::body(&a.body),
            )
        })
        .collect();
    answer(
        &mut Port(app),
        ArtifactAnswer::Held {
            conversation: RowRef(session.to_string()),
            items,
        },
    );
}

pub(crate) fn mirror_forget(app: &mut LiveApp, artifact: &str) {
    answer(
        &mut Port(app),
        ArtifactAnswer::Removed(RowRef(artifact.to_owned())),
    );
}

// Why: the pane has already asked the store for the new session's artifacts,
// so the section is reset and waits for that read rather than asking again.
pub(crate) fn mirror_reset(app: &mut LiveApp, session: Option<&SessionId>) {
    let state = &mut app.transcript.artifacts;
    state.reset(session.map(|s| RowRef(s.to_string())));
    if session.is_some() {
        state.load = systemprompt_ui_sections::artifact::Load::Loading;
    }
}

pub(crate) fn mirror_sent(app: &mut LiveApp, artifact: &str, sent: bool) {
    let id = RowRef(artifact.to_owned());
    let reply = if sent {
        ArtifactAnswer::Sent(id)
    } else {
        ArtifactAnswer::Refused {
            asked: ArtifactAsked::Submit(id),
            problem: ArtifactProblem::NotSent,
        }
    };
    answer(&mut Port(app), reply);
}

pub(crate) fn note_rows(app: &mut LiveApp) {
    let LiveApp { transcript, .. } = app;
    for row in &transcript.rows.rows {
        if let RowKind::Artifact {
            id,
            title,
            kind,
            version,
        } = &row.kind
        {
            transcript.artifacts.note(
                RowRef(id.clone()),
                title.clone(),
                convert::kind(*kind),
                *version,
            );
        }
    }
}
