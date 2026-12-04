//! The watch's reads as the window drives them: one counted watcher while
//! the Drive shows, a read when one is due, a hint or the window's return
//! read at once, and each answer settling the cadence.

use std::time::Instant;

use systemprompt_identifiers::DocumentId;

use super::super::super::destinations::drive::is_open;
use super::super::super::{Effect, LiveApp};
use super::super::actions::{DriveAnswer, DriveRequest};
use systemprompt_ui_sections::drive::{DriveIntent, DriveProblem, dispatch};

use super::browser_notice;
use super::run::DriveUiEffect;

fn open_document(app: &LiveApp) -> Option<DocumentId> {
    app.drive.open.as_ref().map(|o| o.id.clone())
}

// Why: one read of the scope shown, through the section so its rows take
// the answer, and the open document's comments.
fn read(app: &mut LiveApp) {
    app.drive.actions.watch.began();
    dispatch(app, DriveIntent::Refresh);
    if let Some(id) = open_document(app) {
        app.push(Effect::DriveAction(DriveRequest::Comments(id)));
    }
}

// Why: a Drive read made before the instance was applied found no client
// and said the Drive is unavailable; the sync that applies one reads again,
// so the page does not wait on the person's Try again.
pub fn reread_unreached(app: &mut LiveApp) {
    if app.drive.section.failed == Some(DriveProblem::Unreachable) {
        dispatch(app, DriveIntent::Refresh);
    }
}

// Why: the window counts as a watcher while the Drive shows, and the next
// read is asked for on the cadence that follows; a Drive not shown arms
// nothing, and opening it follows afresh.
pub fn follow(app: &mut LiveApp) {
    let shown = is_open(app);
    let began = shown && !app.drive.ui.watching;
    if began {
        app.drive.actions.watch.watch();
        app.drive.actions.watch.began();
        super::super::port::begin(app);
        if let Some(id) = open_document(app) {
            app.push(Effect::DriveAction(DriveRequest::Comments(id)));
        }
    } else if !shown && app.drive.ui.watching {
        app.drive.actions.watch.unwatch();
    }
    app.drive.ui.watching = shown;
    if !shown {
        return;
    }
    let ui = &mut app.drive.ui;
    ui.watch_round = ui.watch_round.wrapping_add(1);
    let round = ui.watch_round;
    let after = app.drive.actions.watch.wait(Instant::now());
    app.push(Effect::DriveUi(DriveUiEffect::Watch { round, after }));
}

pub(crate) fn due(app: &mut LiveApp, round: u64) {
    if round != app.drive.ui.watch_round {
        return;
    }
    if is_open(app) && app.drive.actions.watch.due(Instant::now()) {
        read(app);
    }
    follow(app);
}

// Why: the document's live channel told of a change; read now, or once
// more after the read under way.
pub fn hinted(app: &mut LiveApp) {
    if is_open(app) && app.drive.actions.watch.hinted() {
        read(app);
    }
}

// Why: the window came to the front; read if the last read is old enough.
pub fn focused(app: &mut LiveApp) {
    if is_open(app) && app.drive.actions.watch.focused(Instant::now()) {
        read(app);
    }
}

// Why: what an answer changes beyond the actions' own state: the listing
// settles the watch, a grant change reads the grants again, and the first
// comments mark the threads read.
pub fn answered(app: &mut LiveApp, answer: DriveAnswer) {
    super::super::port::heard(app, &answer);
    super::share_heard::heard(app, &answer);
    let follow_up = match &answer {
        DriveAnswer::Listed { generation, result }
        | DriveAnswer::Searched { generation, result }
            if *generation == app.drive.actions.generation =>
        {
            let watch = &mut app.drive.actions.watch;
            let again = watch.reading && watch.answered(result.is_ok(), Instant::now());
            again.then_some(None)
        },
        DriveAnswer::Shared { id, .. } | DriveAnswer::Revoked { id, .. } => {
            Some(Some(DriveRequest::Grants(id.clone())))
        },
        DriveAnswer::Grants {
            result: Ok(grants),
            id,
        } => {
            let users = grants
                .iter()
                .filter(|g| g.subject_kind == "user")
                .filter_map(|g| {
                    systemprompt_identifiers::UserId::try_new(g.subject_value.clone()).ok()
                })
                .collect::<Vec<_>>();
            (!users.is_empty()).then(|| {
                Some(DriveRequest::People {
                    users,
                    document: Some(id.clone()),
                })
            })
        },
        _ => None,
    };
    app.drive.actions.on_answer(answer);
    browser_notice::after(app);
    match follow_up {
        Some(Some(request)) => app.push(Effect::DriveAction(request)),
        Some(None) => read(app),
        None => {},
    }
}
