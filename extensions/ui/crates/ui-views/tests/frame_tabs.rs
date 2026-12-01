// The tab strip a desktop window draws in place of its sidebar, and the Home
// page its Home button opens: every open session is a tab keyed by its id,
// the open one selected, each press sends its intent, and Home lists the
// sessions and the destinations with search at its head. A tab, a Home row
// and the header carry the session menu, and a delete asks first.

use systemprompt_screens::transcript::{TodoLine, TodoProgress};
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::{
    AppMenuExtras, FrameEvents, FrameIntent, FrameParts, HeaderExtras, HeaderParts, MenuPlace,
    SessionMenu, SessionMenuAction, SizeClass, TabEntry, TabStrip, TitleBarStatus, delete_dialog,
    frame, session_header_with, tab_strip,
};
use systemprompt_ui_views::home::{HomeParts, home_page};

use crate::common::{BRAND, DESKTOP, Host, Run, apply, drawer, find, has, inspector_drawer, run};

fn menu(host: &mut Host) -> &mut bool {
    &mut host.menu
}

fn menu_open_slot(host: &mut Host) -> &mut Option<String> {
    &mut host.session_menu
}

fn menu_of(host: &Host) -> SessionMenu<'_, Host> {
    SessionMenu {
        open: host.session_menu.as_deref(),
        access: menu_open_slot,
    }
}

fn entries(host: &Host) -> Vec<TabEntry> {
    host.ids
        .iter()
        .zip(&host.titles)
        .zip(&host.busy)
        .map(|((id, title), busy)| TabEntry {
            id: id.clone(),
            title: title.clone(),
            project: host.project.as_ref().map(|p| p.name.clone()),
            busy: *busy,
        })
        .collect()
}

fn status(host: &Host) -> TitleBarStatus<'_> {
    TitleBarStatus {
        instance: Some(&host.instance),
        sync: Some(host.sync),
        status_open: false,
        switcher: Some(false),
        palette: None,
        window_controls: 0.0,
        inspector: None,
        key_review: false,
    }
}

fn tabbed_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = host.tokens();
    let tabs = entries(host);
    let selected = host.selected.map(|i| &host.ids[i]);
    let strip = TabStrip {
        tabs: &tabs,
        selected,
        home: host.selected.is_none(),
        menu_open: host.menu,
        menu,
        destinations: &host.destinations,
        status: status(host),
        signed_in: host.signed_in,
        session_menu: Some(menu_of(host)),
        app_menu: AppMenuExtras::default(),
        menu_bar: None,
    };
    let mut layer = Vec::new();
    let bar = tab_strip(t, &strip, host.size, apply, &mut layer);
    let page = HomeParts {
        search: Some(col().key("search-field")),
        project: host.project.as_ref().map(|p| p.name.as_str()),
        destinations: &host.destinations,
        status: status(host),
        signed_in: host.signed_in,
        failed: None,
        account_menu: None,
        session_menu: Some(menu_of(host)),
    };
    let main = home_page(t, &host.sidebar_model(), page, host.size, apply, &mut layer);
    let mut parts = FrameParts::tabbed(bar, main);
    parts.full_page = true;
    parts.selected_tab = selected.cloned();
    parts.width = DESKTOP.0;
    let events = FrameEvents {
        send: apply,
        drawer,
        inspector: inspector_drawer,
    };
    col()
        .w_full()
        .h_full()
        .child(frame(t, &host.frame_model(), host.size, parts, events))
        .children(layer)
}

fn tab(host: &Host, i: usize) -> String {
    format!("tab-{}", host.ids[i].as_ref())
}

#[test]
fn every_open_session_is_a_tab_and_no_sidebar_is_drawn() {
    let mut host = Host::new(BRAND, false);
    host.selected = Some(0);
    let first = tab(&host, 0);
    let second = tab(&host, 1);
    let rt = run(host, tabbed_view, DESKTOP);
    for key in [
        "titlebar",
        "app-menu",
        "home",
        "tabs",
        "new-session",
        first.as_str(),
        second.as_str(),
    ] {
        assert!(has(&rt, key), "the strip draws no {key}");
    }
    assert_eq!(find(&rt, &first).role, "tab");
    assert_eq!(find(&rt, "tabs").role, "tablist");
    assert!(!has(&rt, "sidebar"), "a window with tabs draws no sidebar");
}

#[test]
fn a_tab_selects_closes_and_home_opens_home() {
    let mut host = Host::new(BRAND, false);
    host.selected = Some(0);
    host.size = SizeClass::Regular;
    let id = host.ids[1].clone();
    let open = host.ids[0].clone();
    let second = tab(&host, 1);
    let close = format!("tab-close-{}", open.as_ref());
    let mut rt = run(host, tabbed_view, DESKTOP);
    Run::tap(&mut rt, &second);
    rt.frame(0.0);
    Run::tap(&mut rt, &close);
    rt.frame(0.0);
    Run::tap(&mut rt, "home");
    rt.frame(0.0);
    rt.update(|host, _| {
        assert!(
            host.intents.contains(&FrameIntent::SelectTab(id.clone())),
            "{:?}",
            host.intents
        );
        assert!(
            host.intents.contains(&FrameIntent::CloseTab(open.clone())),
            "{:?}",
            host.intents
        );
        assert!(
            host.intents.contains(&FrameIntent::OpenHome),
            "{:?}",
            host.intents
        );
    });
}

#[test]
fn home_lists_the_sessions_the_project_and_the_destinations() {
    let host = Host::new(BRAND, false);
    let row = format!("session-{}", host.ids[0].as_ref());
    let mut rt = run(host, tabbed_view, DESKTOP);
    for key in [
        "home-page",
        "home-search",
        "search-field",
        "home-projects",
        "add-project",
        "home-new-session",
        "destination-settings",
        "account",
        row.as_str(),
    ] {
        assert!(has(&rt, key), "Home draws no {key}");
    }
    Run::tap(&mut rt, &row);
    rt.frame(0.0);
    Run::tap(&mut rt, "add-project");
    rt.frame(0.0);
    rt.update(|host, _| {
        assert!(
            matches!(host.intents.first(), Some(FrameIntent::SelectSession(_))),
            "{:?}",
            host.intents
        );
        assert!(
            host.intents.contains(&FrameIntent::OpenProjectSwitcher),
            "{:?}",
            host.intents
        );
    });
}

fn menu_header_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = host.tokens();
    let state = host.ready(0);
    let head = HeaderParts {
        state: &state,
        session: &host.ids[0],
    };
    let line = |content: &str, status| TodoLine {
        content: content.to_owned(),
        status,
    };
    let todos = [
        line("Read the store", TodoProgress::Completed),
        line("Write the tests", TodoProgress::InProgress),
        line("Drop the stub", TodoProgress::Cancelled),
    ];
    let extras = HeaderExtras {
        todos: &todos,
        menu: Some(menu_of(host)),
    };
    let mut layer = Vec::new();
    let head = session_header_with(t, &head, extras, host.size, apply, &mut layer);
    col().w_full().h_full().child(head).children(layer)
}

fn confirm_view(host: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    delete_dialog(
        host.tokens(),
        true,
        host.titles[0].as_deref(),
        apply,
        &mut layer,
    );
    col().w_full().h_full().children(layer)
}

#[test]
fn a_tab_s_menu_adds_close_and_close_others_to_the_session_s_own() {
    let mut host = Host::new(BRAND, false);
    host.selected = Some(0);
    let id = host.ids[0].clone();
    let key = MenuPlace::Tab.key(&id);
    host.session_menu = Some(key.clone());
    let mut rt = run(host, tabbed_view, DESKTOP);
    for item in ["close", "close-others", "compact", "delete"] {
        assert!(
            has(&rt, &format!("{key}-{item}")),
            "the tab's menu has no {item}"
        );
    }
    Run::tap(&mut rt, &format!("{key}-close-others"));
    rt.frame(0.0);
    rt.update(move |host, _| {
        assert!(
            host.intents
                .contains(&FrameIntent::CloseOtherTabs(id.clone())),
            "{:?}",
            host.intents
        );
        assert!(host.session_menu.is_none(), "a choice closes the menu");
    });
}

#[test]
fn a_home_row_s_menu_asks_for_the_session_s_action() {
    let mut host = Host::new(BRAND, false);
    let id = host.ids[0].clone();
    let key = MenuPlace::Row.key(&id);
    host.session_menu = Some(key.clone());
    let mut rt = run(host, tabbed_view, DESKTOP);
    assert!(
        has(&rt, &format!("{key}-button")),
        "the row draws no menu trigger"
    );
    assert!(
        !has(&rt, &format!("{key}-close")),
        "only a tab's menu closes tabs"
    );
    Run::tap(&mut rt, &format!("{key}-delete"));
    rt.frame(0.0);
    rt.update(move |host, _| {
        let asked = FrameIntent::SessionAction(id.clone(), SessionMenuAction::Delete);
        assert!(host.intents.contains(&asked), "{:?}", host.intents);
    });
}

#[test]
fn the_header_counts_the_plan_and_carries_the_session_menu() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Regular;
    let key = MenuPlace::Header.key(&host.ids[0]);
    let rt = run(host, menu_header_view, DESKTOP);
    let progress = find(&rt, "todo-progress");
    assert_eq!(progress.label.as_deref(), Some("1 of 2, Write the tests"));
    assert!(
        has(&rt, &format!("{key}-button")),
        "the header draws no menu trigger"
    );
}

#[test]
fn a_delete_asks_first_naming_the_session() {
    let host = Host::new(BRAND, false);
    let title = host.titles[0]
        .clone()
        .unwrap_or_else(|| "Untitled session".to_owned());
    let mut rt = run(host, confirm_view, DESKTOP);
    let dialog = find(&rt, "delete-session-dialog");
    assert_eq!(
        dialog.label.as_deref(),
        Some(format!("Delete \u{201c}{title}\u{201d}?").as_str())
    );
    Run::tap(&mut rt, "delete-session-confirm");
    rt.frame(0.0);
    Run::tap(&mut rt, "delete-session-cancel");
    rt.frame(0.0);
    rt.update(|host, _| {
        assert!(
            host.intents.contains(&FrameIntent::ConfirmDelete),
            "{:?}",
            host.intents
        );
        assert!(
            host.intents.contains(&FrameIntent::CancelDelete),
            "{:?}",
            host.intents
        );
    });
}
