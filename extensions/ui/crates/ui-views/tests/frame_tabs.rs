// The tab strip a desktop window draws in place of its sidebar, and the Home
// page its Home button opens: every open session is a tab keyed by its id,
// the open one selected, each press sends its intent, and Home lists the
// sessions and the destinations with search at its head.

use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::{
    FrameEvents, FrameIntent, FrameParts, SizeClass, TabEntry, TabStrip, TitleBarStatus, frame,
    tab_strip,
};
use systemprompt_ui_views::home::{HomeParts, home_page};

use crate::common::{BRAND, DESKTOP, Host, Run, apply, drawer, find, has, inspector_drawer, run};

fn menu(host: &mut Host) -> &mut bool {
    &mut host.menu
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
    };
    let main = home_page(t, &host.sidebar_model(), page, host.size, apply);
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
    for key in ["titlebar", "app-menu", "home", "tabs", "new-session", first.as_str(), second.as_str()] {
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
        assert!(host.intents.contains(&FrameIntent::SelectTab(id.clone())), "{:?}", host.intents);
        assert!(host.intents.contains(&FrameIntent::CloseTab(open.clone())), "{:?}", host.intents);
        assert!(host.intents.contains(&FrameIntent::OpenHome), "{:?}", host.intents);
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
        assert!(matches!(host.intents.first(), Some(FrameIntent::SelectSession(_))), "{:?}", host.intents);
        assert!(host.intents.contains(&FrameIntent::OpenProjectSwitcher), "{:?}", host.intents);
    });
}
