// The menu bar as the tab strip carries it: at Wide its titles sit right
// after the app menu's button, before Home; narrower they are not drawn and
// the app menu reaches every menu as a cascading submenu, whose items send
// their intents and close the app menu.

use systemprompt_ui_views::components::shortcut::Platform;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::{
    AppMenuExtras, FrameIntent, History, MenuBarModel, MenuBarState, Panels, SizeClass,
    StripMenuBar, TabLayout, TabStrip, TitleBarStatus, menu_bar_model, tab_strip,
};

use crate::common::{BRAND, DESKTOP, Host, Run, apply, find, has, run};

fn menu(host: &mut Host) -> &mut bool {
    &mut host.menu
}

fn open_slot(host: &mut Host) -> &mut Option<String> {
    &mut host.session_menu
}

fn model(host: &Host) -> MenuBarModel {
    let state = MenuBarState {
        history: History::default(),
        panels: Panels::default(),
        tab_layout: TabLayout::TopTabs,
        signed_in: true,
        open_tab: None,
        destinations: &host.destinations,
    };
    menu_bar_model(&state, host.offers, Platform::Other)
}

fn strip_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = host.tokens();
    let bar = model(host);
    let strip = TabStrip {
        tabs: &[],
        selected: None,
        home: true,
        menu_open: host.menu,
        menu,
        destinations: &host.destinations,
        status: TitleBarStatus {
            instance: Some(&host.instance),
            sync: Some(host.sync),
            status_open: false,
            switcher: None,
            palette: None,
            window_controls: 0.0,
            inspector: None,
            key_review: false,
        },
        signed_in: true,
        session_menu: None,
        app_menu: AppMenuExtras {
            reopen_closed: true,
        },
        menu_bar: Some(StripMenuBar {
            model: &bar,
            open: host.session_menu.as_deref(),
            access: open_slot,
            titles: matches!(host.size, SizeClass::Wide),
        }),
    };
    let mut layer = Vec::new();
    let drawn = tab_strip(t, &strip, host.size, apply, &mut layer);
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(drawn)
        .children(layer)
}

#[test]
fn at_wide_the_titles_sit_right_after_the_app_menu() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Wide;
    let rt = run(host, strip_view, DESKTOP);
    let app = find(&rt, "app-menu");
    let titles = find(&rt, "menubar");
    let home = find(&rt, "home");
    let app_end = app.rect[0] + app.rect[2];
    assert!(
        titles.rect[0] >= app_end - 0.5,
        "the titles start after the app menu"
    );
    assert!(titles.rect[0] - app_end < 16.0, "nothing sits between them");
    assert!(
        home.rect[0] >= titles.rect[0] + titles.rect[2] - 0.5,
        "Home follows the titles"
    );
}

#[test]
fn narrower_the_app_menu_cascades_every_menu() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Regular;
    let mut rt = run(host, strip_view, DESKTOP);
    assert!(!has(&rt, "menubar"), "the titles are not drawn at Regular");
    Run::tap(&mut rt, "app-menu");
    rt.frame(0.0);
    for key in [
        "menubar-file",
        "menubar-view",
        "menubar-go",
        "menubar-window",
        "menubar-help",
    ] {
        assert!(has(&rt, key), "the app menu reaches no {key}");
    }
    assert!(
        has(&rt, "app-menu-reopen-tab"),
        "a closed tab waits, so Reopen is listed"
    );
    assert!(!has(&rt, "menu-ZoomIn"), "a closed submenu lists nothing");
    rt.update(|host, _| host.session_menu = Some("view".to_owned()));
    rt.frame(0.0);
    assert!(has(&rt, "menu-ZoomIn") && has(&rt, "menu-SetTabLayout-side"));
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
