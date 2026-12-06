//! The live page joined to the window's web pane each poll: the page's
//! source loaded once it is read, the pane moved with its slot, the page's
//! own messages handed to the router, the observer's reports kept (the
//! heading read, the scroll restored on a reload), the block-numbering script
//! run on each load, and the router's replies posted back in order.

use crate::platform::webview::driver::{PaneDriver, PaneHost};
use crate::platform::webview::observer::restorer;
use crate::platform::webview::pane::Seen;
use crate::platform::webview::policy::Scripts;
use crate::platform::webview::report::Report;
use crate::platform::webview::window::with_panes;

use super::super::super::super::LiveApp;
use super::flow::{frame_message, take_outbox};
use super::timing;

pub(crate) fn serve(app: &mut LiveApp, now: f64) {
    timing::tick(&mut app.drive.ui.live, now);
    with_panes(|host| serve_with(app, host));
}

// Why: a page the instance declared live runs its scripts; any other HTML
// document runs none (DynWork's D5: the instance decides).
// Why: the pane is a native view over the window, so it closes as soon as
// the live page stops being the open document.
fn place<D: PaneDriver>(app: &mut LiveApp, host: &mut PaneHost<D>) {
    let open = app.drive.open.as_ref().map(|o| o.id.clone());
    let ui = &mut app.drive.ui;
    if open.is_none() || open != ui.live.document {
        ui.live_slot.close(host);
        return;
    }
    if std::mem::take(&mut ui.live.reload) {
        ui.live_slot.close(host);
    }
    let d = &ui.live;
    let known = d.permissions.is_some() || d.problem.is_some();
    match (d.document.as_ref(), d.source.as_deref()) {
        (Some(document), Some(html)) if known => {
            let live = d
                .permissions
                .as_ref()
                .is_some_and(|p| p.capabilities.is_some());
            let scripts = if live {
                Scripts::Allowed
            } else {
                Scripts::Blocked
            };
            ui.live_slot.open(host, (document.as_str(), html, scripts));
        },
        (None, _) => ui.live_slot.close(host),
        _ => {},
    }
    if let Some(rect) = ui.live.place {
        ui.live_slot.layout(host, rect);
    }
}

fn report(app: &mut LiveApp, seen: Report) {
    let d = &mut app.drive.ui.live;
    match seen {
        Report::Heading { id } => d.heading = Some(id),
        Report::Scroll { x, y } => {
            if let Some(document) = d.document.clone() {
                d.kept_scroll = Some((document, (x, y)));
            }
        },
        other => super::marks::heard(app, other),
    }
}

fn loaded<D: PaneDriver>(app: &mut LiveApp, host: &mut PaneHost<D>) {
    let ui = &mut app.drive.ui;
    ui.live.loaded = true;
    ui.live.marked_with = None;
    let back = ui
        .live
        .kept_scroll
        .as_ref()
        .filter(|(document, _)| ui.live.document.as_ref() == Some(document))
        .and_then(|(_, (x, y))| restorer(*x, *y));
    if let Some(script) = back {
        ui.live_slot.run(host, &script);
    }
}

pub(crate) fn serve_with<D: PaneDriver>(app: &mut LiveApp, host: &mut PaneHost<D>) {
    if app.drive.ui.live.reload {
        for reply in take_outbox(app) {
            app.drive.ui.live_slot.post(host, &reply);
        }
    }
    place(app, host);
    for seen in host.poll() {
        match seen {
            Seen::Ready(_) => loaded(app, host),
            Seen::Frame(_, payload) => frame_message(app, &payload),
            Seen::Report(_, seen) => report(app, seen),
        }
    }
    super::marks::mark(app, host);
    for reply in take_outbox(app) {
        app.drive.ui.live_slot.post(host, &reply);
    }
}
