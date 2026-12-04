// The open document's chrome: the comments button carries the count of
// open threads, and a document tab takes the width its name needs up to a
// cap, so a short name is read whole.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::drag_list::DragState;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::drive::workspace::DocThreads;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::tabs::{
    DocTab, DocTabKind, DocTabs, TabHost, TabIntent, doc_tabs,
};

use crate::drive_workspace_host::{WorkspaceApp, thread, view};
use crate::views_support::{BRAND, REGULAR, find, has, run};
use crate::work_support::{PANE, tokens};

fn workspace(threads: DocThreads) -> WorkspaceApp {
    let mut app = WorkspaceApp::new(BRAND, false, SizeClass::Regular, REGULAR);
    app.doc.threads = threads;
    app
}

#[test]
fn the_comments_button_carries_the_open_thread_count() {
    let rt = run(
        workspace(DocThreads::Ready(vec![
            thread("t-1", Some(1), false),
            thread("t-2", None, false),
            thread("t-3", None, true),
        ])),
        view,
        REGULAR,
        false,
    );
    let count = find(&rt, "workspace-comments-toggle-count");
    assert_eq!(count.text.as_deref(), Some("2"));
    let rt = run(
        workspace(DocThreads::Ready(vec![thread("t-3", None, true)])),
        view,
        REGULAR,
        false,
    );
    assert!(has(&rt, "workspace-comments-toggle"));
    assert!(!has(&rt, "workspace-comments-toggle-count"));
}

struct Tabs {
    tabs: DocTabs,
}

fn drag(h: &mut Tabs) -> &mut DragState {
    &mut h.tabs.drag
}
const fn moved(_: &mut Tabs, _: usize, _: usize) {}
fn send(_: &mut Tabs, _: TabIntent) {}

fn strip(h: &Tabs, _: &mut Cx<Tabs>) -> El {
    let t = tokens(BRAND, false);
    let mut layer = Vec::new();
    let strip = doc_tabs(
        t,
        &h.tabs,
        (PANE.0, SizeClass::Regular),
        TabHost { drag, moved, send },
        &mut layer,
    );
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(strip)
        .children(layer)
}

fn tabs(titles: &[(&str, DocTabKind)]) -> Tabs {
    let tabs: Vec<DocTab> = titles
        .iter()
        .enumerate()
        .map(|(i, (title, kind))| DocTab {
            id: DocumentId::new(format!("d{i}")),
            title: (*title).to_owned(),
            kind: *kind,
        })
        .collect();
    Tabs {
        tabs: DocTabs {
            locale: Locale::En,
            selected: tabs.first().map(|tab| tab.id.clone()),
            tabs,
            drag: DragState::default(),
            overflow: false,
        },
    }
}

#[test]
fn a_tab_takes_the_width_its_name_needs_up_to_a_cap() {
    let rt = crate::work_support::run(
        tabs(&[
            ("Reply to Ana", DocTabKind::Text),
            ("Q3", DocTabKind::Sheet),
        ]),
        strip,
        false,
    );
    let wide = find(&rt, "doc-tab-d0").rect[2];
    let short = find(&rt, "doc-tab-d1").rect[2];
    assert!(
        wide > short,
        "a longer name takes more room: {wide} vs {short}"
    );
    let size = tokens(BRAND, false).kit.ty.ui.size;
    assert!(
        wide >= size * 0.6 * 12.0,
        "a name of 12 characters is not cut short: {wide}"
    );
    let rt = crate::work_support::run(
        tabs(&[(
            "An unusually long name for a quarterly planning deck",
            DocTabKind::Deck,
        )]),
        strip,
        false,
    );
    let long = find(&rt, "doc-tab-d0").rect[2];
    assert!(long >= wide, "the longest takes the cap: {long} vs {wide}");
    assert!(long <= size.mul_add(16.0, 1.0), "the cap holds: {long}");
}
