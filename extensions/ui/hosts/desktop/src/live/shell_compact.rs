//! The shell at Compact: a phone-narrow window keeps the title bar (the
//! open session's header in it) and the sidebar as a drawer, with search
//! in the sidebar.

use systemprompt_harness::client::screen::frame::TitleBarModel;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::{
    AccountMenu, FrameParts, HeaderParts, ListExtras, SidebarParts, SizeClass, session_header,
    sidebar_layered, titlebar,
};

use super::destinations::{brain, drive, governance, notifications};
use super::shell::{Shell, account_menu, leaves, reading};
use super::{LiveApp, intents, settings};

fn header(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<El> {
    app.open.as_ref().map(|o| {
        let state = o.header();
        let head = HeaderParts {
            state: &state,
            session: &o.id,
        };
        session_header(t, &head, size, intents::frame)
    })
}

// Why: a phone-narrow window keeps the title bar (the session header in it)
// and the sidebar as a drawer, with search in the sidebar.
pub(super) fn drawer_parts(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    shell: Shell<'_>,
) -> FrameParts {
    let open = app.drawer.is_open();
    let (main, docked) = if app.settings_open() {
        (settings::page(app, t, size, shell.reduced_motion), None)
    } else if let Some((page, _)) = drive::page(app, t, size) {
        (leaves(page), None)
    } else if let Some(page) = governance::page(app, t, size) {
        (leaves(page), None)
    } else if let Some((page, _)) = brain::page(app, t, size) {
        (leaves(page), None)
    } else if let Some(page) = notifications::page(app, t, size) {
        (leaves(page), None)
    } else {
        reading(app, t, size, &shell)
    };
    let project = shell.project.zip(app.project.as_deref());
    let bar = TitleBarModel::new(
        open,
        project,
        usize::from(project.is_some()),
        !shell.signed_in,
    );
    let side = SidebarParts {
        destinations: shell.destinations,
        search: Some(shell.search),
        filter: None,
        status: shell.status,
        signed_in: shell.signed_in,
        open,
        failed: app.list_failed.as_deref(),
    };
    // Why: the foot's instance control is the account menu's trigger; its
    // popup goes to the frame's layer, over the drawer.
    let menu = AccountMenu {
        open: app.account_menu,
        access: account_menu,
    };
    let extras = ListExtras {
        account_menu: Some(menu),
        ..ListExtras::default()
    };
    let mut layer = Vec::new();
    let rows = app.sidebar_rows();
    let drawn = sidebar_layered(t, &rows, side, &extras, size, intents::frame, &mut layer);
    let mut parts = FrameParts::new(
        titlebar(
            t,
            &bar,
            &shell.status,
            header(app, t, size),
            size,
            intents::frame,
        ),
        drawn,
        main,
    );
    parts.composer = docked;
    parts.inspector = super::inspector::content(app, t, size);
    parts.layer = layer;
    parts
}
