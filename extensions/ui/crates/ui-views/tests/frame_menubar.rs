// The menu bar's one model and the in-app bar drawn from it: every item
// names a command the table holds, enabled and checked follow the window,
// a left-out control's item goes with it, the Mac and the other platforms
// set the application's items out differently, and the bar draws its titles,
// opens a menu with its items keyed, and a choice sends its intent.

use systemprompt_screens::store::SessionId;
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::shortcut::Platform;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::frame::{
    Destination, FrameIntent, FrameOffers, History, MenuBarEntry, MenuBarModel, MenuBarState,
    MenuId, Panels, WindowMenuBar, frame_commands, menu_bar, menu_bar_model,
};

use crate::common::{BRAND, DESKTOP, Host, Run, apply, has, run};

fn destination(id: &str, label: &str, refused: bool) -> Destination {
    Destination {
        id: id.to_owned(),
        label: label.to_owned(),
        icon: &kit_glyphs::GRID,
        count: None,
        selected: false,
        unavailable: refused.then(|| "Not on this instance".to_owned()),
    }
}

fn listed() -> Vec<Destination> {
    vec![
        destination("drive", "Drive", false),
        destination("brain", "Brain", true),
        destination("settings", "Settings", false),
    ]
}

fn state<'a>(destinations: &'a [Destination], tab: Option<&'a SessionId>) -> MenuBarState<'a> {
    MenuBarState {
        history: History::default(),
        panels: Panels {
            sidebar: true,
            pane: false,
        },
        signed_in: true,
        open_tab: tab,
        destinations,
    }
}

fn bar(platform: Platform, offers: FrameOffers) -> MenuBarModel {
    let ds = listed();
    menu_bar_model(&state(&ds, None), offers, platform)
}

fn keys(model: &MenuBarModel, id: MenuId) -> Vec<String> {
    model
        .menu(id)
        .map_or_else(Vec::new, |m| m.items().map(|i| i.key.clone()).collect())
}

#[test]
fn every_item_names_a_command_in_the_table() {
    for platform in [Platform::Mac, Platform::Other] {
        let model = bar(platform, FrameOffers::ALL);
        let items: Vec<_> = model.menus.iter().flat_map(|m| m.items()).collect();
        assert!(!items.is_empty());
        for item in items {
            assert!(
                frame_commands().iter().any(|c| c.id == item.id),
                "{} is not in the table",
                item.id
            );
            assert!(
                item.key.starts_with(&format!("menu-{}", item.id)),
                "{}",
                item.key
            );
        }
        for m in &model.menus {
            assert!(
                matches!(m.entries.first(), Some(MenuBarEntry::Item(_))),
                "{:?} leads with a separator",
                m.id
            );
            assert!(
                matches!(m.entries.last(), Some(MenuBarEntry::Item(_))),
                "{:?} ends with a separator",
                m.id
            );
        }
    }
}

#[test]
fn enabled_and_checked_follow_the_window() {
    let ds = listed();
    let model = menu_bar_model(&state(&ds, None), FrameOffers::ALL, Platform::Other);
    let item = |key: &str| {
        model
            .item(key)
            .cloned()
            .unwrap_or_else(|| panic!("no {key}"))
    };
    assert!(
        !item("menu-GoBack").enabled,
        "nothing behind, so Back cannot act"
    );
    assert_eq!(item("menu-ToggleSidebar").checked, Some(true));
    assert_eq!(item("menu-ToggleInspector").checked, Some(false));
    let close = item("menu-CloseTab");
    assert!(
        !close.enabled && close.intent.is_none(),
        "no tab is open to close"
    );
    assert!(
        !item("menu-OpenDestination-brain").enabled,
        "a refused destination is listed disabled"
    );
    assert_eq!(
        item("menu-NewSession")
            .keybind_label(Platform::Other)
            .as_deref(),
        Some("Ctrl+N")
    );

    let tab = SessionId::parse(&format!("ses_{:026x}", 9)).unwrap_or_else(|e| panic!("{e}"));
    let mut open = state(&ds, Some(&tab));
    open.history = History {
        back: true,
        forward: false,
        reopen: true,
    };
    let model = menu_bar_model(&open, FrameOffers::ALL, Platform::Other);
    let close = model
        .item("menu-CloseTab")
        .cloned()
        .unwrap_or_else(|| panic!("no close"));
    assert!(close.enabled);
    assert_eq!(close.intent, Some(FrameIntent::CloseTab(tab.clone())));
    assert!(model.item("menu-GoBack").is_some_and(|i| i.enabled));
    assert!(model.item("menu-GoForward").is_some_and(|i| !i.enabled));
}

#[test]
fn a_control_the_host_leaves_out_takes_its_item_with_it() {
    let offers = FrameOffers {
        palette: false,
        project_switcher: false,
        ..FrameOffers::ALL
    };
    let model = bar(Platform::Other, offers);
    assert!(model.item("menu-OpenPalette").is_none());
    assert!(model.item("menu-OpenProjectSwitcher").is_none());
    assert!(model.item("menu-OpenHome").is_some());
}

#[test]
fn view_toggles_the_two_sides_and_steps_the_zoom() {
    let ds = listed();
    let mut open = state(&ds, None);
    open.panels.pane = true;
    let model = menu_bar_model(&open, FrameOffers::ALL, Platform::Other);
    let item = |key: &str| {
        model
            .item(key)
            .cloned()
            .unwrap_or_else(|| panic!("no {key}"))
    };
    let sidebar = item("menu-ToggleSidebar");
    assert_eq!(sidebar.checked, Some(true));
    assert_eq!(
        sidebar.intent,
        Some(FrameIntent::Work(WorkIntent::ToggleSidebar))
    );
    let pane = item("menu-ToggleInspector");
    assert_eq!(pane.checked, Some(true));
    assert_eq!(pane.intent, Some(FrameIntent::Work(WorkIntent::TogglePane)));
    assert_eq!(item("menu-ZoomIn").intent, Some(FrameIntent::ZoomIn));
    assert_eq!(
        item("menu-ZoomOut")
            .keybind_label(Platform::Other)
            .as_deref(),
        Some("Ctrl+-")
    );
    assert_eq!(item("menu-ZoomReset").intent, Some(FrameIntent::ZoomReset));
    let view = keys(&model, MenuId::View);
    assert!(
        view.contains(&"menu-ZoomIn".to_owned())
            && view.contains(&"menu-ToggleInspector".to_owned())
            && !view.iter().any(|k| k.contains("TabLayout")),
        "{view:?}"
    );
}

#[test]
fn the_mac_keeps_the_application_items_in_the_app_menu() {
    let mac = bar(Platform::Mac, FrameOffers::ALL);
    let app = keys(&mac, MenuId::App);
    assert!(app.contains(&"menu-About".to_owned()));
    assert!(app.contains(&"menu-OpenDestination-settings".to_owned()));
    assert!(
        !keys(&mac, MenuId::File).contains(&"menu-Quit".to_owned()),
        "the system's Quit stands"
    );
    assert!(!keys(&mac, MenuId::Go).contains(&"menu-OpenDestination-settings".to_owned()));

    let other = bar(Platform::Other, FrameOffers::ALL);
    assert!(other.menu(MenuId::App).is_none());
    let file = keys(&other, MenuId::File);
    assert!(
        file.contains(&"menu-Quit".to_owned())
            && file.contains(&"menu-OpenDestination-settings".to_owned())
    );
    assert!(keys(&other, MenuId::Help).contains(&"menu-About".to_owned()));
    assert!(keys(&other, MenuId::Go).contains(&"menu-OpenDestination-drive".to_owned()));
    assert_eq!(
        other.step("file", false),
        Some(MenuId::Help),
        "Left from the first wraps to the last"
    );
    assert_eq!(other.step("file", true), Some(MenuId::View));
}

fn open_slot(host: &mut Host) -> &mut Option<String> {
    &mut host.session_menu
}

fn bar_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = host.tokens();
    let ds = listed();
    let model = menu_bar_model(&state(&ds, None), host.offers, Platform::Other);
    let mut layer = Vec::new();
    let bar = WindowMenuBar {
        model,
        open: host.session_menu.clone(),
        access: open_slot,
        titles: true,
    };
    let drawn = menu_bar(t, &bar, host.size, apply, &mut layer);
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(drawn)
        .children(layer)
}

#[test]
fn the_bar_draws_its_titles_and_a_menu_lists_its_items() {
    let host = Host::new(BRAND, false);
    let mut rt = run(host, bar_view, DESKTOP);
    for key in [
        "menubar",
        "menubar-file",
        "menubar-view",
        "menubar-go",
        "menubar-window",
        "menubar-help",
    ] {
        assert!(has(&rt, key), "the bar draws no {key}");
    }
    assert!(
        !has(&rt, "menubar-app"),
        "the application menu is the Mac's"
    );
    assert!(!has(&rt, "menu-NewSession"), "a closed menu lists nothing");
    Run::tap(&mut rt, "menubar-file");
    rt.frame(0.0);
    assert!(has(&rt, "menu-NewSession") && has(&rt, "menu-CloseTab") && has(&rt, "menu-Quit"));
    assert!(
        !has(&rt, "menu-OpenHome"),
        "only the open menu lists its items"
    );
    Run::tap(&mut rt, "menu-CloseTab");
    rt.frame(0.0);
    Run::tap(&mut rt, "menu-NewSession");
    rt.frame(0.0);
    rt.update(|host, _| {
        assert!(
            !host
                .intents
                .iter()
                .any(|i| matches!(i, FrameIntent::CloseTab(_))),
            "a disabled item is inert"
        );
        assert!(
            host.intents.contains(&FrameIntent::NewSession),
            "{:?}",
            host.intents
        );
        assert!(host.session_menu.is_none(), "a choice closes the menu");
    });
}
