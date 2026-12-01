//! The desktop shell at Regular and Wide: the tab strip across the top (or
//! the side tabs at the leading edge, as the person's layout says) and,
//! under it, Home, the open session (its header over the transcript, the
//! composer docked), a new empty session or Settings. No sidebar: search
//! lives on Home.
//! At Compact the title bar and the sidebar drawer, as before.

use systemprompt_harness::client::screen::governance::InstanceName;
use systemprompt_ui_views::components::shortcut::Platform;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, Key, KeyEvent, col, row};
use systemprompt_ui_views::composer::{EmptyParts, Placement, composer_with, empty_session_with};
use systemprompt_ui_views::docks::{dock, with_composer};
use systemprompt_ui_views::frame::{
    AccountMenu, AppMenuExtras, Destination, FrameParts, HeaderExtras, HeaderParts, SizeClass,
    TabStrip, TitleBarStatus, session_header_with,
};
use systemprompt_ui_views::home::{HomeParts, home_page};
use systemprompt_ui_views::pickers::PickerKind;
use systemprompt_ui_views::transcript::transcript;

use super::destinations::{brain, drive, governance, notifications};
use super::intents::{self, C_HOST, D_HOST, T_HOST};
use super::{LiveApp, Page, settings};

pub(super) use super::shell_compact::drawer_parts;

/// What the view hands either shell: the bar's status, the project's name,
/// the search field, the destinations and whether an account is signed in.
pub struct Shell<'a> {
    pub status: TitleBarStatus<'a>,
    pub project: Option<&'a str>,
    pub search: El,
    pub destinations: &'a [Destination],
    pub signed_in: bool,
    pub reduced_motion: bool,
}

// Why: a destination's page answers Escape that nothing inside it took by
// going back to the open session, else Home. The page is wrapped so a key
// handler of its own stays its own.
pub(super) fn leaves(page: El) -> El {
    col()
        .key("destination-page")
        .w_full()
        .h_full()
        .child(page)
        .on_key(|s: &mut LiveApp, ev: &KeyEvent, _| {
            matches!(ev.key, Key::Escape) && s.leave_destination()
        })
}

fn switch_project(s: &mut LiveApp) {
    intents::frame(
        s,
        systemprompt_ui_views::frame::FrameIntent::OpenProjectSwitcher,
    );
}

fn strings_instance(name: &InstanceName) -> String {
    match name {
        InstanceName::Label(label) | InstanceName::Host(label) => label.clone(),
        InstanceName::LabelAndHost { label, host } => format!("{label} ({host})"),
    }
}

fn app_menu(s: &mut LiveApp) -> &mut bool {
    &mut s.app_menu
}

pub(super) fn account_menu(s: &mut LiveApp) -> &mut bool {
    &mut s.account_menu
}

pub(super) fn tabbed(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    shell: Shell<'_>,
    layer: &mut Vec<El>,
) -> FrameParts {
    let home = app.page == Page::Home;
    let entries = app.tab_entries(shell.project);
    let bar_model = super::menubar::model(
        app,
        shell.destinations,
        shell.status.offers(),
        Platform::Other,
    );
    let strip = TabStrip {
        tabs: &entries,
        selected: app.current(),
        home,
        menu_open: app.app_menu,
        menu: app_menu,
        destinations: shell.destinations,
        status: shell.status,
        signed_in: shell.signed_in,
        session_menu: Some(super::session_menu::menu_lens(app)),
        app_menu: AppMenuExtras {
            reopen_closed: app.can_reopen_tab(),
        },
        menu_bar: super::menubar::strip(app, &bar_model, size),
    };
    let (bar, side) = super::layout::caption(app, t, &strip, size, layer);
    let mut parts = if app.settings_open() {
        let page = settings::page(app, t, size, shell.reduced_motion);
        let mut parts = FrameParts::tabbed(bar, page);
        parts.full_page = true;
        parts
    } else if let Some((page, inspector)) = drive::page(app, t, size) {
        let mut parts = FrameParts::tabbed(bar, leaves(page));
        parts.full_page = true;
        parts.inspector = inspector;
        parts
    } else if let Some(page) = governance::page(app, t, size) {
        let mut parts = FrameParts::tabbed(bar, leaves(page));
        parts.full_page = true;
        parts
    } else if let Some((page, inspector)) = brain::page(app, t, size) {
        let mut parts = FrameParts::tabbed(bar, leaves(page));
        parts.full_page = true;
        parts.inspector = inspector;
        parts
    } else if let Some(page) = notifications::page(app, t, size) {
        let mut parts = FrameParts::tabbed(bar, leaves(page));
        parts.full_page = true;
        parts
    } else if home {
        let page = HomeParts {
            search: Some(shell.search),
            project: shell.project,
            destinations: shell.destinations,
            status: shell.status,
            signed_in: shell.signed_in,
            failed: app.list_failed.as_deref(),
            account_menu: Some(AccountMenu {
                open: app.account_menu,
                access: account_menu,
            }),
            session_menu: Some(super::session_menu::menu_lens(app)),
        };
        let drawn = home_page(t, &app.sidebar_rows(), page, size, intents::frame, layer);
        let mut parts = FrameParts::tabbed(bar, drawn);
        parts.full_page = true;
        parts
    } else {
        let (main, docked) = reading(app, t, size, &shell);
        // Why: with the title in its tab, the session's header (its state,
        // its model, its changes) heads the conversation instead of the bar.
        let s = &t.layout.space;
        let main = match extended_header(app, t, size, layer) {
            // Why: the header is its own band on the ground over the
            // conversation, and the conversation is cut at its top edge, so
            // a scrolled reply passes under the band and never through it.
            Some(head) => col()
                .key("session")
                .w_full()
                .h_full()
                .child(
                    row()
                        .key("session-head")
                        .w_full()
                        .pt(s.sm)
                        .pb(s.sm)
                        .fill(t.kit.c.bg_base)
                        .child(head),
                )
                .child(
                    col()
                        .key("session-body")
                        .w_full()
                        .grow(1.0)
                        .min_h(s.none)
                        .clip_soft(s.none)
                        .child(main),
                ),
            None => main,
        };
        let mut parts = FrameParts::tabbed(bar, main);
        parts.composer = docked;
        parts.inspector = super::inspector::content(app, t, size);
        parts
    };
    parts.selected_tab = app.current().cloned();
    parts.side = side;
    parts
}

pub(super) fn reading(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    shell: &Shell<'_>,
) -> (El, Option<El>) {
    // Why: a changed file's diff stands in for the conversation, under the
    // same header and tab strip, until Back.
    if let Some(page) = super::edits::view::page(app, t, size) {
        return (page, None);
    }
    let mut chips = app.composer.clone();
    chips.model = app.model_name().map(str::to_owned);
    chips.picking_model = app.picker.kind() == Some(PickerKind::Model);
    if app.open.is_some() {
        let docked = composer_with(
            t,
            &chips,
            C_HOST,
            size,
            Placement::Docked,
            &app.composer_extras(),
        );
        let stacked = with_composer(dock(t, &app.dock, size, D_HOST, false), docked);
        let stacked = super::edits::view::with_strip(app, t, size, stacked);
        return (transcript(t, &app.transcript, T_HOST, size), Some(stacked));
    }
    let centred = composer_with(
        t,
        &chips,
        C_HOST,
        size,
        Placement::Centred,
        &app.composer_extras(),
    );
    // Why: the empty page names where a send would go: the project, and the
    // instance in the foot line; the wash behind it stills under reduced
    // motion and while a run starts.
    let parts = EmptyParts {
        project: shell.project.map(str::to_owned),
        hint: app.active_instance().map(|row| strings_instance(&row.name)),
        running: app.composer.is_streaming(),
        reduced_motion: shell.reduced_motion,
        switch_project: Some(switch_project),
        ..EmptyParts::default()
    };
    (
        empty_session_with(t, &[], centred, size, intents::composer, &parts),
        None,
    )
}

// Why: under the tab strip the header also carries the todo progress and
// the session menu, its popup in the window's layer.
fn extended_header(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> Option<El> {
    let o = app.open.as_ref()?;
    let state = o.header();
    let head = HeaderParts {
        state: &state,
        session: &o.id,
    };
    let todos = app.todo_lines();
    let extras = HeaderExtras {
        todos: &todos,
        menu: Some(super::session_menu::menu_lens(app)),
    };
    Some(session_header_with(
        t,
        &head,
        extras,
        size,
        intents::frame,
        layer,
    ))
}
