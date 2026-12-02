//! The shell drawn on the shared frame: the bar with the drawer toggle and
//! the sync dot, the drawer with every destination (the unadmitted ones
//! disabled with their reason) and the account
//! line, and the main area showing the top route's page, or home. The safe
//! area pads the frame on every side and the keyboard's inset replaces the
//! bottom one while it is taller, so the focused field stays above it.

use systemprompt_screens::frame::{FrameModel, MainArea, TitleBarModel};
use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use super::{
    PhoneShell, Route, apply, destinations, gate, gate_intents, home, sessions, sessions_filter,
};
use crate::frame::work::WorkIntent;
use crate::frame::{
    Destination, FrameEvents, FrameIntent, FrameParts, SidebarParts, SizeClass, TitleBarStatus,
    frame, sidebar_with, titlebar,
};
use crate::signin::Insets;

pub const HOME_KEY: &str = "phone-home";

// Why: the frame lays its root out under the key "frame"; its width is the
// window's, which picks the size class, so a rotation re-lays the shell out
// from the same state.
const FRAME_KEY: &str = "frame";

#[must_use]
pub fn insets(safe_area: [f32; 4], keyboard: f32) -> [f32; 4] {
    let [top, right, bottom, left] = safe_area;
    [top, right, bottom.max(keyboard), left]
}

pub fn view(shell: &PhoneShell, cx: &mut Cx<PhoneShell>) -> El {
    let t = current().tokens(cx.system_dark());
    let width = cx.layout_with(FRAME_KEY, |r| r[2]).unwrap_or_default();
    let size = SizeClass::from_width(width);
    let open = shell.drawer.is_open();
    let session = &shell.session;
    // Why: the shell draws only what it wires. The phone has no project,
    // palette or working pane, and no instance page yet, so those controls
    // are left out; the sync dot opens the drawer, whose account row holds
    // the sync line and its Retry, so no status popup is ever open.
    let status = TitleBarStatus {
        instance: None,
        sync: Some(session.sync),
        status_open: false,
        switcher: None,
        palette: None,
        window_controls: 0.0,
        pane: None,
        key_review: false,
    };
    let bar = TitleBarModel {
        sidebar_open: open,
        project: None,
        projects: 0,
        signed_in: session.signed_in,
    };
    let admitted = destinations::admitted(&session.admitted);
    let entries: Vec<Destination> = destinations::ALL
        .iter()
        .filter(|d| d.in_drawer())
        .map(|d| Destination {
            id: d.id().to_owned(),
            label: d.label().to_owned(),
            icon: d.icon(),
            count: d.count(shell),
            selected: shell.stack.destination() == Some(d.id()),
            unavailable: destinations::unavailable(session, d.feature()),
        })
        .collect();
    let today = chrono::Utc::now().date_naive();
    let listed = sessions::drawn(shell, today);
    let side = SidebarParts {
        destinations: &entries,
        search: None,
        filter: sessions_filter::filter(t, shell, size),
        status,
        signed_in: session.signed_in,
        open,
        failed: listed.failed.as_deref(),
    };
    let top = shell.stack.top().and_then(|route| {
        Some((
            route,
            admitted.iter().find(|d| d.id() == route.destination)?,
        ))
    });
    let header = top.and_then(|(route, d)| d.header(t, shell, route, size));
    let docked = top.and_then(|(route, d)| d.composer(t, shell, route, size));
    let page = top.map(|(route, d)| (route.clone(), d.page(t, shell, route, size)));
    let (main_area, main): (MainArea<Route>, El) = match page {
        Some((route, page)) => (MainArea::Screen(route), page),
        None => (
            MainArea::Home,
            col()
                .key(HOME_KEY)
                .w_full()
                .child(home::page(t, shell, size)),
        ),
    };
    let stage = gate::stage(&shell.gate);
    let model = FrameModel {
        gated: stage.is_some(),
        sidebar_open: open,
        main: main_area,
    };
    let mut parts = FrameParts::new(
        titlebar(t, (&bar, &status), header, size, apply),
        sidebar_with(t, (&listed.model, side), &listed.extras, size, apply),
        main,
    );
    parts.composer = docked;
    parts.drawer = shell.drawer;
    parts.columns = shell.columns;
    parts.safe_area = insets(cx.safe_area(), cx.keyboard_inset());
    // Why: the gate lifts its own actions over the keyboard and the safe
    // area's foot, so the frame pads only the other three edges under it.
    if let Some(stage) = stage {
        let [top, right, bottom, left] = cx.safe_area();
        let lift = Insets {
            keyboard: cx.keyboard_inset(),
            safe_bottom: bottom,
            ..Insets::default()
        };
        parts.gate = Some(gate_intents::gate(t, shell, stage, lift, size));
        parts.safe_area = [top, right, 0.0, left];
    }
    parts.width = width;
    parts.reduced_motion = cx.is_reduced_motion();
    // Why: Android's system back gesture owns the left edge; the drawer opens
    // from the bar's toggle.
    parts.drawer_edge_drag = false;
    parts.offers = status.offers();
    let events = FrameEvents {
        send: apply,
        drawer: |s: &mut PhoneShell| &mut s.drawer,
        work: |s: &mut PhoneShell, intent: WorkIntent| apply(s, FrameIntent::Work(intent)),
        columns: |s: &mut PhoneShell| &mut s.columns,
    };
    frame(t, &model, size, parts, events)
}
