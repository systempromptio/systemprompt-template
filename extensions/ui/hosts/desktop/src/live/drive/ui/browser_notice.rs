//! What the browser owes an answer beyond the section: the owners a listing
//! named are asked for once and given to the section's rows, and a change
//! the window itself refuses is told as the section's notice.

use systemprompt_ui_sections::drive::{DriveNotice, DriveNoticeTitle, DriveProblem};
use systemprompt_ui_sections::scheduled::InstanceFault;

use super::super::super::{Effect, LiveApp};
use super::super::actions::DriveRequest;

// Why: a write this person's access does not allow is never sent; the
// notice says so rather than the press doing nothing.
pub(super) const fn refuse(app: &mut LiveApp, title: DriveNoticeTitle) {
    app.drive.section.notice = Some(DriveNotice {
        title,
        problem: DriveProblem::Instance(InstanceFault::Forbidden),
    });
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
