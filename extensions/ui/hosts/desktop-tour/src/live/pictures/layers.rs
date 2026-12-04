//! The window's layers over a page: the command palette open over Home, a
//! session row's menu open, the delete confirmation asked for, a toast for
//! a notice that arrived while the inbox was closed, and the working pane
//! opened with nothing chosen.

use systemprompt_ui_desktop::live::destinations::notifications::NoticeEvent;
use systemprompt_ui_desktop::live::{Event, LiveApp, SessionAction, intents, work};
use systemprompt_ui_views::components::palette;
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::frame::{FrameIntent, MenuPlace};

use super::super::states_inbox::{inbox_of, notice};
use super::super::{Observed, SceneError, settled, signed_in};

fn home(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    intents::frame(&mut app, FrameIntent::OpenHome);
    Ok(app)
}

pub(super) fn palette_open(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = home(o)?;
    palette::open(&mut app.palette);
    Ok(settled(app))
}

pub(super) fn row_menu(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = home(o)?;
    app.session_menu = Some(MenuPlace::Row.key(&o.session.id));
    Ok(settled(app))
}

pub(super) fn delete_dialog(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = home(o)?;
    app.session_action(o.session.id.clone(), SessionAction::Delete);
    if app.confirm_delete.is_none() {
        return Err(SceneError::Unmet("the delete was not asked"));
    }
    Ok(settled(app))
}

pub(super) fn notice_toast(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = home(o)?;
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(vec![
        notice(1, true)?,
    ]))));
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(vec![
        notice(2, false)?,
        notice(1, true)?,
    ]))));
    if app.toasts.queue.shown().is_empty() {
        return Err(SceneError::Unmet("no toast was raised"));
    }
    Ok(settled(app))
}

pub(super) fn pane_empty(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    work::work(&mut app, WorkIntent::TogglePane);
    if !app.work.side.open || app.work.pane.current().is_some() {
        return Err(SceneError::Unmet("the pane did not open empty"));
    }
    Ok(settled(app))
}
