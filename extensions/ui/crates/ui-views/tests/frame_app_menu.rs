// The app menu in the sidebar's head and the menu bar's titles in the
// title bar: at Wide the titles sit right after the sidebar's toggle;
// narrower they are not drawn and the app menu reaches every menu as a
// cascading submenu, whose items send their intents and close the app menu.

use systemprompt_ui_views::components::shortcut::Platform;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::work::sidebar_default;
use systemprompt_ui_views::frame::{
    AppMenu, FrameIntent, History, ListExtras, MenuBarState, Panels, SidebarParts, SizeClass,
    WindowMenuBar, menu_bar_model, sidebar_layered, titlebar_with,
};

use crate::common::{BRAND, DESKTOP, Host, Run, WIDE, apply, find, has, run, status};

fn menu(host: &mut Host) -> &mut bool {
    &mut host.menu
}

fn open_slot(host: &mut Host) -> &mut Option<String> {
    &mut host.session_menu
}

fn bar(host: &Host) -> WindowMenuBar<Host> {
    let state = MenuBarState {
        history: History::default(),
        panels: Panels::default(),
        signed_in: true,
        open_tab: None,
        destinations: &host.destinations,
    };
    WindowMenuBar {
        model: menu_bar_model(&state, host.offers, Platform::Other),
        open: host.session_menu.clone(),
        access: open_slot,
        titles: matches!(host.size, SizeClass::Wide),
    }
}

fn chrome_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = host.tokens();
    let mut layer = Vec::new();
    let titles = bar(host);
    let top = titlebar_with(
        t,
        &host.titlebar_model(),
        &status(host),
        None,
        Some((&titles, &mut layer)),
        host.size,
        apply,
    );
    let extras = ListExtras {
        app_menu: Some(AppMenu {
            open: host.menu,
            access: menu,
            reopen_closed: true,
            bar: Some(bar(host)),
        }),
        ..ListExtras::default()
    };
    let parts = SidebarParts {
        destinations: &host.destinations,
        search: None,
        filter: None,
        status: status(host),
        signed_in: true,
        open: true,
        failed: None,
    };
    let side = sidebar_layered(
        t,
        &host.sidebar_model(),
        parts,
        &extras,
        host.size,
        apply,
        &mut layer,
    );
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(top)
        .child(
            col()
                .key("side")
                .w(sidebar_default(t))
                .grow(1.0)
                .child(side),
        )
        .children(layer)
}

#[test]
fn at_wide_the_titles_follow_the_sidebar_toggle() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Wide;
    let rt = run(host, chrome_view, WIDE);
    let toggle = find(&rt, "toggle-sidebar");
    let titles = find(&rt, "menubar");
    let toggle_end = toggle.rect[0] + toggle.rect[2];
    assert!(
        titles.rect[0] >= toggle_end - 0.5,
        "the titles start after the toggle"
    );
    assert!(
        titles.rect[0] - toggle_end < 16.0,
        "nothing sits between them"
    );
    let top = find(&rt, "titlebar");
    assert!(
        titles.rect[1] >= top.rect[1] - 0.5 && titles.rect[1] < top.rect[1] + top.rect[3],
        "the titles sit in the title bar's row"
    );
    assert!(
        has(&rt, "app-menu"),
        "the sidebar's head keeps the app menu"
    );
}

#[test]
fn narrower_the_app_menu_cascades_every_menu() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Regular;
    let mut rt = run(host, chrome_view, DESKTOP);
    assert!(!has(&rt, "menubar"), "the titles are not drawn at Regular");
    Run::tap(&mut rt, "app-menu");
    rt.frame(0.0);
    for key in [
        "menubar-file",
        "menubar-view",
        "menubar-go",
        "menubar-window",
        "menubar-help",
        "app-menu-search-sessions",
        "app-menu-about",
        "app-menu-quit",
    ] {
        assert!(has(&rt, key), "the app menu lists no {key}");
    }
    assert!(
        has(&rt, "app-menu-reopen-tab"),
        "a closed session waits, so Reopen is listed"
    );
    assert!(!has(&rt, "menu-ZoomIn"), "a closed submenu lists nothing");
    rt.update(|host, _| host.session_menu = Some("view".to_owned()));
    rt.frame(0.0);
    assert!(has(&rt, "menu-ZoomIn") && has(&rt, "menu-ToggleInspector"));
    Run::tap(&mut rt, "menu-ZoomIn");
    rt.frame(0.0);
    rt.update(|host, _| {
        assert!(
            host.intents.contains(&FrameIntent::ZoomIn),
            "{:?}",
            host.intents
        );
        assert!(!host.menu, "a choice closes the app menu");
        assert!(host.session_menu.is_none(), "and the submenu");
    });
}
