//! The shell's header row inputs: the one app menu (the header row's lead
//! zone, or the drawer's head at Compact), the columns' fit the row's zones
//! line up with, and the session header the centre zone carries.

use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::work::{Fit, Shown};
use systemprompt_ui_views::frame::{
    AppMenu, Destination, FrameOffers, HeaderExtras, HeaderParts, SizeClass, session_header,
    session_header_with,
};

use super::{LiveApp, intents};

const fn app_menu(s: &mut LiveApp) -> &mut bool {
    &mut s.app_menu
}

// Why: the one app menu, drawn in the header row's lead zone, or in the
// drawer's head at Compact, where the row has no room for it.
pub(super) fn menu(
    app: &LiveApp,
    destinations: &[Destination],
    offers: FrameOffers,
) -> AppMenu<LiveApp> {
    AppMenu {
        open: app.app_menu,
        access: app_menu,
        reopen_closed: app.can_reopen(),
        bar: super::menubar::window_bar(app, destinations, offers),
    }
}

// Why: a page drawn whole, or a closed pane, leaves no pane column, so the
// bar's trail zone shrinks to its controls as the frame gives the pane's
// width to the conversation.
pub(super) fn bar_fit(fit: Fit, no_pane: bool) -> Fit {
    if !no_pane {
        return fit;
    }
    Fit {
        chat: fit.chat + fit.pane.taken(),
        pane: Shown::Closed,
        ..fit
    }
}

pub(super) fn header(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<El> {
    app.open.as_ref().map(|o| {
        let state = o.header();
        let head = HeaderParts {
            locale: app.locale,
            state: &state,
            session: &o.id,
        };
        session_header(t, &head, size, intents::frame)
    })
}

// Why: in the header row of a desktop window the header also carries the
// todo progress and the session menu, its popup in the window's layer.
pub(super) fn extended_header(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> Option<El> {
    let o = app.open.as_ref()?;
    let state = o.header();
    let head = HeaderParts {
        locale: app.locale,
        state: &state,
        session: &o.id,
    };
    let todos = app.todo_lines();
    let extras = HeaderExtras {
        todos: &todos,
        menu: Some(super::session_menu::menu_lens(app)),
        artifacts: Some((
            &app.transcript.artifacts,
            super::artifact::dispatch_artifact,
        )),
    };
    Some(session_header_with(
        t,
        &head,
        extras,
        (size, intents::frame),
        layer,
    ))
}
