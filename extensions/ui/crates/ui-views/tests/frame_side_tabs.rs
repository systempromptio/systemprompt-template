// Side tabs: with `TabLayout::SideTabs` the open sessions are a strip at the
// window's leading edge under a one-row caption, on the window's material
// with a hairline at its trailing edge; it folds to an icon rail, each row
// sends its intent, and the top strip is kept where the preference is Top
// tabs or no side strip is passed. Compact keeps its drawer.

use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::{
    AppMenuExtras, FrameEvents, FrameIntent, FrameParts, LayoutPrefs, SessionMenu, SizeClass,
    TabEntry, TabLayout, TabStrip, TitleBarStatus, frame, side_caption, side_tabs, tab_strip,
};

use crate::common::{
    BRAND, DESKTOP, Host, Run, apply, drawer, find, has, inspector_drawer, run, width,
};

fn menu(host: &mut Host) -> &mut bool {
    &mut host.menu
}

fn menu_slot(host: &mut Host) -> &mut Option<String> {
    &mut host.session_menu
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

fn view(host: &Host, prefs: LayoutPrefs, pass_side: bool) -> El {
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
        session_menu: Some(SessionMenu {
            open: host.session_menu.as_deref(),
            access: menu_slot,
        }),
        app_menu: AppMenuExtras::default(),
        menu_bar: None,
    };
    let mut layer = Vec::new();
    let side = prefs.tabs == TabLayout::SideTabs && pass_side;
    let bar = if side {
        side_caption(t, &strip, host.size, apply, &mut layer)
    } else {
        tab_strip(t, &strip, host.size, apply, &mut layer)
    };
    let mut parts = FrameParts::tabbed(bar, col().key("page"));
    parts.full_page = true;
    parts.width = DESKTOP.0;
    parts.layout = prefs;
    parts.side = side.then(|| side_tabs(t, &strip, prefs.side_open, host.size, apply, &mut layer));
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

fn side_prefs(open: bool) -> LayoutPrefs {
    LayoutPrefs {
        tabs: TabLayout::SideTabs,
        side_open: open,
        ..LayoutPrefs::default()
    }
}

fn side_view(host: &Host, _: &mut Cx<Host>) -> El {
    view(host, side_prefs(true), true)
}

fn rail_view(host: &Host, _: &mut Cx<Host>) -> El {
    view(host, side_prefs(false), true)
}

fn unpassed_view(host: &Host, _: &mut Cx<Host>) -> El {
    view(host, side_prefs(true), false)
}

fn top_view(host: &Host, _: &mut Cx<Host>) -> El {
    view(host, LayoutPrefs::default(), true)
}

fn row_key(host: &Host, i: usize) -> String {
    format!("side-tab-{}", host.ids[i].as_ref())
}

#[test]
fn side_tabs_lead_the_body_under_a_caption_with_no_tabs() {
    let mut host = Host::new(BRAND, false);
    host.selected = Some(0);
    let t = host.tokens();
    let first = row_key(&host, 0);
    let rt = run(host, side_view, DESKTOP);
    let (strip, bar) = (find(&rt, "side-tabs"), find(&rt, "titlebar"));
    assert!(strip.rect[0] < 0.5, "the strip is at the leading edge");
    assert!(
        strip.rect[1] >= bar.rect[1] + bar.rect[3] - 0.5,
        "under the caption"
    );
    assert!((width(&strip) - t.layout.sidebar_width).abs() < 0.5);
    assert!(strip.fill.a < 0.01, "the strip is on the window's material");
    assert_eq!(strip.border_color, Some(t.kit.c.border_muted));
    assert_eq!(find(&rt, &first).role, "tab");
    assert_eq!(find(&rt, "side-tab-list").role, "tablist");
    for gone in ["tabs", "home", "new-session"] {
        assert!(!has(&rt, gone), "the caption still draws {gone}");
    }
    for kept in ["side-home", "side-new-session", "app-menu"] {
        assert!(has(&rt, kept), "no {kept}");
    }
    let row = find(&rt, &first);
    assert!(row.rect[3] + 0.5 >= SizeClass::Regular.rows(t).row);
}

#[test]
fn the_rail_folds_the_strip_to_its_glyphs() {
    let mut host = Host::new(BRAND, false);
    host.selected = Some(0);
    let t = host.tokens();
    let close = format!("side-tab-close-{}", host.ids[0].as_ref());
    let rt = run(host, rail_view, DESKTOP);
    let strip = find(&rt, "side-tabs");
    assert!(
        width(&strip) < t.layout.sidebar_width - 0.5,
        "the rail is narrower"
    );
    assert!(!has(&rt, &close), "a rail row has no close");
}

#[test]
fn a_side_tab_selects_closes_and_home_and_new_send_their_intents() {
    let mut host = Host::new(BRAND, false);
    host.selected = Some(0);
    host.size = SizeClass::Regular;
    let open = host.ids[0].clone();
    let other = host.ids[1].clone();
    let second = row_key(&host, 1);
    let close = format!("side-tab-close-{}", open.as_ref());
    let mut rt = run(host, side_view, DESKTOP);
    for key in [
        second.as_str(),
        close.as_str(),
        "side-home",
        "side-new-session",
        "side-tabs-toggle",
    ] {
        Run::tap(&mut rt, key);
        rt.frame(0.0);
    }
    rt.update(|host, _| {
        for want in [
            FrameIntent::SelectTab(other.clone()),
            FrameIntent::CloseTab(open.clone()),
            FrameIntent::OpenHome,
            FrameIntent::NewSession,
            FrameIntent::ToggleSidebar,
        ] {
            assert!(
                host.intents.contains(&want),
                "{want:?} not in {:?}",
                host.intents
            );
        }
    });
}

#[test]
fn top_tabs_or_no_side_strip_keep_the_top_strip() {
    for v in [top_view as fn(&Host, &mut Cx<Host>) -> El, unpassed_view] {
        let mut host = Host::new(BRAND, false);
        host.selected = Some(0);
        let rt = run(host, v, DESKTOP);
        assert!(has(&rt, "tabs"), "the top strip is drawn");
        assert!(!has(&rt, "side-tabs"), "no side strip");
    }
}
