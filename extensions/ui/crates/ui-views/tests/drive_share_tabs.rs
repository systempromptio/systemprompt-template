// The document tabs beside a chat: each tab shows its document, closes on
// its own button and moves on Alt and an arrow; past the pane's
// width the rest wait in the overflow menu, and the selected tab stays.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::drag_list::DragState;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Key, KeyEvent, Mods, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::tabs::{
    DocTab, DocTabKind, DocTabs, TabHost, TabIntent, doc_tabs,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::work_support::{BRAND, PANE, assert_labelled, click, find, has, run, tokens};

struct Host {
    tabs: DocTabs,
    moves: Vec<(usize, usize)>,
    intents: Vec<TabIntent>,
}

fn drag(h: &mut Host) -> &mut DragState {
    &mut h.tabs.drag
}
fn moved(h: &mut Host, from: usize, to: usize) {
    h.moves.push((from, to));
}
fn send(h: &mut Host, i: TabIntent) {
    h.intents.push(i);
}

fn view(h: &Host, _: &mut Cx<Host>) -> El {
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

fn host(count: usize, selected: usize) -> Host {
    let tabs: Vec<DocTab> = (0..count)
        .map(|i| DocTab {
            id: DocumentId::new(format!("d{i}")),
            title: format!("Doc {i}"),
            kind: DocTabKind::Text,
        })
        .collect();
    Host {
        tabs: DocTabs {
            locale: Locale::En,
            selected: Some(tabs[selected].id.clone()),
            tabs,
            drag: DragState::default(),
            overflow: false,
        },
        moves: Vec::new(),
        intents: Vec::new(),
    }
}

#[test]
fn a_tab_shows_its_document_and_closes_on_its_button() {
    let mut rt = run(host(2, 0), view, false);
    assert_labelled(&rt);
    assert!(!has(&rt, "doc-tab-more"), "two tabs fit");
    click(&mut rt, "doc-tab-close-d1");
    rt.update(|h, _| {
        assert_eq!(h.intents, [TabIntent::Close(RowRef("d1".to_owned()))]);
    });
}

#[test]
fn alt_and_an_arrow_move_the_focused_tab() {
    let mut rt = run(host(2, 0), view, false);
    rt.update(|_, tx| tx.focus("doc-tab-d1".to_owned(), true));
    rt.frame(0.0);
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    rt.key(KeyEvent {
        key: Key::Left,
        mods: alt,
    });
    rt.frame(0.0);
    rt.update(|h, _| assert_eq!(h.moves, [(1, 0)]));
}

#[test]
fn tabs_past_the_width_wait_in_the_overflow_and_the_selected_one_stays() {
    let mut rt = run(host(12, 11), view, false);
    assert!(
        has(&rt, "doc-tab-d11"),
        "the selected tab stays in the strip"
    );
    assert!(!has(&rt, "doc-tab-d10"));
    let more = find(&rt, "doc-tab-more");
    assert!(more.label.unwrap_or_default().ends_with("more documents"));
    click(&mut rt, "doc-tab-more");
    rt.update(|h, _| {
        assert_eq!(h.intents, [TabIntent::ToggleOverflow]);
        h.intents.clear();
        h.tabs.overflow = true;
    });
    rt.frame(0.0);
    click(&mut rt, "doc-tab-more-d10");
    rt.update(|h, _| {
        assert_eq!(
            h.intents.first(),
            Some(&TabIntent::Select(RowRef("d10".to_owned())))
        );
    });
}

mod link_rules {
    use systemprompt_ui_views::components::locale::Locale;
    use systemprompt_ui_views::drive::share::rules::{LinkDraft, LinkRule, link_draft};

    use crate::drive_share_panel::{host, panel, view};
    use crate::work_support::{find, run};

    #[test]
    fn a_link_lives_thirty_days_unless_fewer_and_its_password_keeps_the_rules() {
        let none = LinkDraft {
            password: None,
            days: 30,
        };
        assert_eq!(link_draft("", None), Ok(none));
        assert_eq!(link_draft("   ", Some(7)).map(|d| d.days), Ok(7));
        assert_eq!(
            link_draft("correct horse", Some(1)),
            Ok(LinkDraft {
                password: Some("correct horse".to_owned()),
                days: 1
            })
        );
        assert_eq!(link_draft("short", Some(7)), Err(LinkRule::Password));
        assert_eq!(
            link_draft(&"é".repeat(37), Some(7)),
            Err(LinkRule::Password)
        );
        assert!(link_draft(&"é".repeat(36), Some(7)).is_ok());
        assert_eq!(link_draft("", Some(0)), Err(LinkRule::Days));
        assert_eq!(link_draft("", Some(31)), Err(LinkRule::Days));
    }

    #[test]
    fn the_panel_says_the_rules_and_a_broken_one_shuts_create() {
        let rt = run(host(panel(Locale::En)), view, false);
        assert_eq!(
            find(&rt, "share-link-rules").text.as_deref(),
            Some("A link lasts up to 30 days. A password, if set, takes 8 characters or more.")
        );
        let mut p = panel(Locale::En);
        p.link_rule = Some(LinkRule::Days);
        let rt = run(host(p), view, false);
        assert_eq!(
            find(&rt, "share-link-rule").label.as_deref(),
            Some("Pick an expiry from tomorrow to 30 days from now.")
        );
    }
}
