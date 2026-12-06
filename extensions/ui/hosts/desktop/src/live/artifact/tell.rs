//! The agent told of a person's edit once it has landed: one short message in
//! the person's locale, sent to the open session the way a submitted form is,
//! never through the composer.

use systemprompt_models::session::run::Delivery;
use systemprompt_ui_screens::build::composer::Submission;
use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactAsked, ArtifactProblem, EditNote, answer, tell_text,
};
use systemprompt_ui_sections::row::RowRef;

use super::super::effect::Outgoing;
use super::super::work::WorkEffect;
use super::super::{Effect, LiveApp};
use super::port::Port;

fn untold(app: &mut LiveApp, id: RowRef) {
    answer(
        &mut Port(app),
        ArtifactAnswer::Refused {
            asked: ArtifactAsked::Tell(id),
            problem: ArtifactProblem::Untold,
        },
    );
}

pub(crate) fn tell(app: &mut LiveApp, id: RowRef, title: &str, version: u32, notes: &[EditNote]) {
    let Some(session) = app.current().cloned() else {
        untold(app, id);
        return;
    };
    let directory = app
        .open
        .as_ref()
        .and_then(|o| o.session.as_ref())
        .map(|s| s.directory.clone())
        .or_else(|| app.project.clone());
    let Some(directory) = directory else {
        untold(app, id);
        return;
    };
    let text = tell_text(app.locale, title, version, notes);
    let outgoing = Outgoing {
        submission: Submission::text(text, Delivery::default()),
        model: app.model.clone(),
        effort: None,
    };
    app.push(Effect::Work(WorkEffect::TellAgent {
        artifact: id.0,
        session,
        directory,
        outgoing,
    }));
}

pub(crate) fn told(app: &mut LiveApp, artifact: &str, sent: bool) {
    let id = RowRef(artifact.to_owned());
    if sent {
        answer(&mut Port(app), ArtifactAnswer::Told(id));
    } else {
        untold(app, id);
    }
}
