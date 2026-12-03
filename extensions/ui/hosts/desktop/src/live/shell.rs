//! The desktop shell: the one header row over three columns at Regular and
//! Wide.
//!
//! The header's zones line up with the columns (the app menu in its lead, the
//! page's layer in its centre, the working pane's layer in its trail):
//!
//! the sidebar (the open sessions at its head, Home, the project's sessions,
//! the destinations and the account), the centre (the open session's
//! transcript over the docked composer, the empty session's centred composer,
//! Home, or the section in hand as its own view), and the working pane on the
//! right, as the fit shares out the window's width.
//!
//! A section in hand puts its switch in the header's centre zone: its own view
//! in the centre with a row's detail in the pane, or the conversation in the
//! centre with the section in the pane. The session's header then sits over
//! the reading column instead of in the row.
//!
//! Settings is a whole page beside the sidebar. At Compact the sidebar is a
//! drawer and the pane a pushed page over the conversation.

use systemprompt_harness::client::screen::frame::TitleBarModel;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, col};
use systemprompt_ui_views::composer::{EmptyParts, Placement, composer_with, empty_session_with};
use systemprompt_ui_views::docks::slot_view;
use systemprompt_ui_views::frame::{
    AccountMenu, Destination, FrameParts, ListExtras, SidebarParts, SizeClass, TitleBarStatus,
    sidebar_layered,
};
use systemprompt_ui_views::home::{HomeParts, home_page};
use systemprompt_ui_views::pickers::PickerKind;
use systemprompt_ui_views::transcript::transcript;

use super::intents::{self, C_HOST, D_HOST, T_HOST};
use super::shell_head::{bar_fit, extended_header, header, menu};
use super::update::view::BarParts;
use super::{LiveApp, Page, session_menu, settings, work};

systemprompt_ui_views::components::opaque_debug!(Shell<'_>);

/// What the view hands the shell: the bar's status,
///
/// the project's name, the search field, the destinations, whether an account
/// is signed in, reduced motion, the window's width, which the fit shares out,
/// and what the window's own buttons take at the header row's trailing edge.
pub struct Shell<'a> {
    pub status: TitleBarStatus<'a>,
    pub project: Option<&'a str>,
    pub search: El,
    pub destinations: &'a [Destination],
    pub signed_in: bool,
    pub reduced_motion: bool,
    pub width: f32,
    pub caption_trailing: f32,
}

fn switch_project(s: &mut LiveApp) {
    intents::frame(
        s,
        systemprompt_ui_views::frame::FrameIntent::OpenProjectSwitcher,
    );
}

const fn account_menu(s: &mut LiveApp) -> &mut bool {
    &mut s.account_menu
}

// Why: what the centre column holds: its page, the composer's place
// docked under it, and whether the page is drawn whole (Home, Settings)
// rather than in the reading column.
struct Centre {
    main: El,
    composer: Option<El>,
    whole: bool,
}

// Why: the open session's composer place, the subject chip over it while
// the conversation is bound; the slot under the chip is the dock's.
fn composer_place(app: &LiveApp, t: &'static Tokens, size: SizeClass, slot: El) -> El {
    match work::view::chip(t, app, size) {
        Some(chip) => col()
            .key("composer-place")
            .w_full()
            .gap(t.layout.space.xxs)
            .child(chip)
            .child(slot),
        None => slot,
    }
}

fn reading(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    shell: &Shell<'_>,
) -> (El, Option<El>) {
    let mut chips = app.composer.clone();
    chips.model = app.model_name().map(str::to_owned);
    chips.picking_model = app.picker.kind() == Some(PickerKind::Model);
    if app.open.is_some() {
        let docked = composer_with(
            t,
            &chips,
            C_HOST,
            (size, Placement::Docked),
            &app.composer_extras(),
        );
        // Why: whatever blocks the conversation takes the composer's place.
        let slot = slot_view(t, &app.dock, size, D_HOST, docked);
        let place = composer_place(app, t, size, slot);
        return (transcript(t, &app.transcript, T_HOST, size), Some(place));
    }
    let centred = composer_with(
        t,
        &chips,
        C_HOST,
        (size, Placement::Centred),
        &app.composer_extras(),
    );
    // Why: a subject bound from the pane before any session is open still
    // goes with the first send, so the empty page's composer names it too.
    let centred = composer_place(app, t, size, centred);
    // Why: the empty page names where a send would go: the project.
    let parts = EmptyParts {
        project: shell.project.map(str::to_owned),
        switch_project: Some(switch_project),
        ..EmptyParts::default()
    };
    (
        empty_session_with(t, &[], centred, (size, intents::composer), &parts),
        None,
    )
}

// Why: Home lists the project's sessions with the account's words; its
// search field and account menu are the sidebar's, drawn once.
fn centre(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    shell: &Shell<'_>,
    layer: &mut Vec<El>,
) -> Centre {
    if app.settings_open() {
        let main = settings::page(app, t, size, shell.reduced_motion);
        return Centre {
            main,
            composer: None,
            whole: true,
        };
    }
    if super::scheduled::is_open(app) || super::knowledge::is_open(app) {
        return Centre {
            main: super::knowledge::centre_page(app, t, size, layer),
            composer: None,
            whole: true,
        };
    }
    if let Page::Section(view) = &app.page {
        return Centre {
            main: work::view::section_body(t, app, size, *view),
            composer: None,
            whole: true,
        };
    }
    if app.page == Page::Home {
        let page = HomeParts {
            search: None,
            project: shell.project,
            // Why: the sidebar lists the destinations while it is open, so
            // Home's own column drops them rather than list them twice.
            destinations: if app.work.sidebar.open {
                &[]
            } else {
                shell.destinations
            },
            status: shell.status,
            signed_in: shell.signed_in,
            failed: app.list_failed.as_deref(),
            account_menu: None,
            session_menu: Some(session_menu::menu_lens(app)),
        };
        let main = home_page(t, &app.sidebar_rows(), page, (size, intents::frame), layer);
        return Centre {
            main,
            composer: None,
            whole: true,
        };
    }
    let (main, composer) = reading(app, t, size, shell);
    Centre {
        main,
        composer,
        whole: false,
    }
}

// Why: the sidebar on every size: the open sessions at its head in the
// order Ctrl+Tab walks them, Home marked while it is the page, the search
// field, the project's sessions, the destinations and the account row,
// whose menu and the open sessions' menus open into the window's layer.
fn sidebar(
    app: &LiveApp,
    (t, size): (&'static Tokens, SizeClass),
    shell: Shell<'_>,
    open: bool,
    layer: &mut Vec<El>,
) -> El {
    let extras = ListExtras {
        account_menu: Some(AccountMenu {
            open: app.account_menu,
            access: account_menu,
        }),
        open: app.open_sessions(shell.project),
        open_menu: Some(session_menu::open_menu(app)),
        home: app.page == Page::Home,
        app_menu: size
            .is_compact()
            .then(|| menu(app, shell.destinations, shell.status.offers())),
        ..ListExtras::default()
    };
    let extent = SidebarParts {
        destinations: shell.destinations,
        search: Some(shell.search),
        filter: None,
        status: shell.status,
        signed_in: shell.signed_in,
        open,
        failed: app.list_failed.as_deref(),
    };
    sidebar_layered(
        t,
        (&app.sidebar_rows(), extent),
        &extras,
        (size, intents::frame),
        layer,
    )
}

// Why: one set of parts for every size; the frame lays them out as three
// columns at Regular and Wide, and as the drawer and the pushed page at
// Compact. The pane is drawn while the person has it open, on Home too; the
// fit hides it on a window too narrow and Settings draws none.
pub(super) fn parts(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    shell: Shell<'_>,
    layer: &mut Vec<El>,
) -> FrameParts {
    let compact = size.is_compact();
    let open = if compact {
        app.drawer.is_open()
    } else {
        app.work.sidebar.open
    };
    let Centre {
        main,
        composer,
        whole,
    } = centre(app, t, size, &shell, layer);
    let project = shell.project.zip(app.project.as_deref());
    let bar = TitleBarModel::new(
        open,
        project,
        usize::from(project.is_some()),
        !shell.signed_in,
    );
    let head = if whole {
        None
    } else if compact {
        header(app, t, size)
    } else {
        extended_header(app, t, size, layer)
    };
    // Why: the switch takes the header's centre zone, so the session's
    // header moves to the head of the reading column under it.
    let switch = super::layers::centre(app);
    let (head, reading_head) = if switch.is_some() {
        (None, head)
    } else {
        (head, None)
    };
    let status = shell.status;
    let width = shell.width;
    let caption_trailing = shell.caption_trailing;
    let lead = (!compact).then(|| menu(app, shell.destinations, status.offers()));
    let reduced_motion = shell.reduced_motion;
    let drawn = sidebar(app, (t, size), shell, open, layer);
    let fit = work::view::fitted(app, width);
    // Why: Settings alone is drawn with no pane (F-D30); Home keeps the
    // pane beside it, so the header's pane toggle opens it there too.
    let pane_beside = app.work.side.open && !app.settings_open();
    let parts = BarParts {
        model: &bar,
        status: &status,
        header: head,
        menu: lead.as_ref(),
        centre: switch,
        pane: super::layers::pane(app, t, size),
        fit: (!compact).then(|| bar_fit(fit, !pane_beside)),
        drag: app.work.columns,
        caption_trailing,
        reduced_motion,
    };
    let top = super::update::view::titlebar(app, t, parts, size, layer);
    let mut parts = FrameParts::new(top, drawn, main);
    parts.composer = composer;
    parts.full_page = whole;
    parts.head = reading_head;
    parts.pane = pane_beside.then(|| work::view::pane(t, app, size, layer));
    parts.fit = fit;
    parts.columns = app.work.columns;
    parts
}
