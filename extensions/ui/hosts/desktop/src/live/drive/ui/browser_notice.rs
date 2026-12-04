//! What the browser owes an answer beyond the section: a revision restored
//! on the open document reads its preview again, the owners a listing named
//! are asked for once and given to the section's rows, and a change the
//! window itself refuses is told as the section's notice.

use systemprompt_ui_sections::drive::{DriveNotice, DriveProblem, NoticeTitle};
use systemprompt_ui_sections::scheduled::InstanceFault;

use super::super::super::destinations::drive::DriveEffect;
use super::super::super::{Effect, LiveApp};
use super::super::actions::{DriveAnswer, DriveRequest};

// Why: a write this person's access does not allow is never sent; the
// notice says so rather than the press doing nothing.
pub(super) fn refuse(app: &mut LiveApp, title: NoticeTitle) {
    app.drive.section.notice = Some(DriveNotice {
        title,
        problem: DriveProblem::Instance(InstanceFault::Forbidden),
    });
}

pub(super) fn heard(app: &mut LiveApp, answer: &DriveAnswer) {
    if let DriveAnswer::Restored { id, result: Ok(_) } = answer
        && app.drive.open.as_ref().is_some_and(|o| &o.id == id)
    {
        app.push(Effect::Drive(DriveEffect::Preview(id.clone())));
    }
}

// Why: after the actions took an answer: the owners of the documents it
// listed are named, each asked for once, and the names read so far are
// given to the section's rows.
pub(super) fn after(app: &mut LiveApp) {
    let users = app.drive.actions.unnamed_owners();
    if !users.is_empty() {
        app.push(Effect::DriveAction(DriveRequest::Owners(users)));
    }
    super::super::port::named(app);
}
