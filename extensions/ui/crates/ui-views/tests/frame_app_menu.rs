// The one app menu in the header row's lead zone, after the sidebar's
// toggle and the brand mark: no row of menu titles is drawn at any width,
// and the app menu reaches every menu as a cascading submenu, whose items
// send their intents and close the app menu. A docked sidebar carries no
// app menu of its own.

use systemprompt_ui_views::components::shortcut::Platform;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::work::sidebar_default;
use systemprompt_ui_views::frame::{
    AppMenu, FrameIntent, History, ListExtras, MenuBarState, Panels, SidebarParts, SizeClass,
    WindowMenuBar, menu_bar_model, sidebar_layered, titlebar_with,
};

use crate::common::{BRAND, DESKTOP, Host, Run, WIDE, apply, find, has, run, status};

const fn menu(host: &mut Host) -> &mut bool {
    &mut host.menu
}

const fn open_slot(host: &mut Host) -> &mut Option<String> {
    &mut host.session_menu
}

fn bar(host: &Host) -> WindowMenuBar<Host> {
    let state = MenuBarState {
        locale: systemprompt_ui_views::components::locale::Locale::En,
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
    }
}

fn app_menu(host: &Host) -> AppMenu<Host> {
    AppMenu {
        open: host.menu,
        access: menu,
        reopen_closed: true,
        bar: Some(bar(host)),
    }
}

fn chrome_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = host.tokens();
    let mut layer = Vec::new();
    let lead = app_menu(host);
    let top = titlebar_with(
        t,
        (&host.titlebar_model(), &status(host)),
        None,
        Some((&lead, &mut layer)),
        (host.size, apply),
    );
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
        (&host.sidebar_model(), parts),
        &ListExtras::default(),
        (host.size, apply),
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
fn the_lead_zone_holds_the_toggle_the_brand_and_the_menu_in_order() {
    for (size, window) in [(SizeClass::Regular, DESKTOP), (SizeClass::Wide, WIDE)] {
        let mut host = Host::new(BRAND, false);
        host.size = size;
        let rt = run(host, chrome_view, window);
        assert!(!has(&rt, "menubar"), "{size:?}: no row of menu titles");
        let top = find(&rt, "titlebar");
        let toggle = find(&rt, "toggle-sidebar");
        let mark = find(&rt, "brand-mark");
        let trigger = find(&rt, "app-menu");
        assert!(toggle.rect[0] < mark.rect[0] && mark.rect[0] < trigger.rect[0]);
        for e in [&mark, &trigger] {
            assert!(
                e.rect[1] >= top.rect[1] - 0.5 && e.rect[1] < top.rect[1] + top.rect[3],
                "{size:?}: {:?} sits outside the header row",
                e.key
            );
        }
        assert_eq!(
            rt.elements()
                .iter()
                .filter(|e| e.key.as_deref() == Some("app-menu") && !e.exiting)
                .count(),
            1,
            "{size:?}: one app menu in the window"
        );
    }
}

#[test]
fn the_app_menu_cascades_every_menu() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Regular;
    let mut rt = run(host, chrome_view, DESKTOP);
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
