use systemprompt_models::session::{IdClock, SessionId};
use systemprompt_ui_screens::sidebar::{
    DayBucket, EmptyList, RowNotice, SessionEntry, SidebarModel, SidebarRow,
};
use systemprompt_ui_tour::probe::{has_state, keyed_node};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Key, Runtime};
use systemprompt_ui_views::frame::{FrameIntent, SessionMenu, SizeClass, TitleBarStatus};
use systemprompt_ui_views::home::{HomeParts, home_page};

use crate::views_support::{BRAND, find, focused, has, press, read, run, tokens};

const WINDOW: (f32, f32) = (1000.0, 700.0);
const SLACK: f32 = 0.5;

struct HomeHost {
    model: SidebarModel,
    ids: Vec<SessionId>,
    failed: Option<String>,
    intents: Vec<FrameIntent>,
    menu: Option<String>,
    with_menu: bool,
}

fn menu_of(host: &mut HomeHost) -> &mut Option<String> {
    &mut host.menu
}

fn apply(host: &mut HomeHost, intent: FrameIntent) {
    host.intents.push(intent);
}

fn view(host: &HomeHost, _: &mut Cx<HomeHost>) -> El {
    let t = tokens(BRAND, false);
    let status = TitleBarStatus {
        locale: Locale::En,
        instance: None,
        sync: None,
        status_open: false,
        switcher: None,
        palette: None,
        window_controls: 0.0,
        pane: None,
        key_review: false,
    };
    let parts = HomeParts {
        search: None,
        project: Some("Acme"),
        destinations: &[],
        status,
        signed_in: true,
        failed: host.failed.as_deref(),
        account_menu: None,
        session_menu: host.with_menu.then_some(SessionMenu {
            open: host.menu.as_deref(),
            access: menu_of,
        }),
    };
    let mut layer = Vec::new();
    home_page(
        t,
        &host.model,
        parts,
        (SizeClass::Regular, apply),
        &mut layer,
    )
}

fn entry(id: &SessionId, title: &str, selected: bool) -> SidebarRow {
    SidebarRow::Session(SessionEntry {
        id: id.clone(),
        title: Some(title.to_owned()),
        depth: 0,
        has_children: false,
        expanded: false,
        selected,
        busy: false,
        last_activity: None,
        notice: None,
        mode: None,
    })
}

fn host(selected: Option<usize>) -> HomeHost {
    let clock = IdClock::new();
    let ids: Vec<SessionId> = (0..2).map(|_| SessionId::mint(&clock)).collect();
    let model = SidebarModel::Rows(vec![
        SidebarRow::Header(DayBucket::Today),
        entry(&ids[0], "Review the release notes", selected == Some(0)),
        entry(&ids[1], "Draft the onboarding guide", selected == Some(1)),
    ]);
    HomeHost {
        model,
        ids,
        failed: None,
        intents: Vec::new(),
        menu: None,
        with_menu: false,
    }
}

fn empty_host(model: SidebarModel, failed: Option<&str>) -> HomeHost {
    HomeHost {
        model,
        ids: Vec::new(),
        failed: failed.map(str::to_owned),
        intents: Vec::new(),
        menu: None,
        with_menu: false,
    }
}

fn home(host: HomeHost) -> Runtime<HomeHost> {
    run(host, view, WINDOW, false)
}

fn row_key(id: &SessionId) -> String {
    format!("session-{}", id.as_ref())
}

fn tab_to(rt: &mut Runtime<HomeHost>, key: &str) {
    for _ in 0..40 {
        if focused(rt).as_deref() == Some(key) {
            break;
        }
        press(rt, Key::Tab);
    }
    assert_eq!(focused(rt).as_deref(), Some(key), "Tab reaches {key}");
}

fn reach_row(rt: &mut Runtime<HomeHost>, key: &str) {
    let mut seen = Vec::new();
    for _ in 0..40 {
        let now = focused(rt);
        if now.as_deref().is_some_and(|k| k.starts_with("session-")) {
            break;
        }
        seen.push(now);
        press(rt, Key::Tab);
    }
    for _ in 0..20 {
        if focused(rt).as_deref() == Some(key) {
            break;
        }
        press(rt, Key::Down);
    }
    assert_eq!(
        focused(rt).as_deref(),
        Some(key),
        "the keyboard reaches {key}; Tab visited {seen:?}"
    );
}

fn sent_new_session(rt: &mut Runtime<HomeHost>) -> bool {
    read(rt, |h: &HomeHost| {
        h.intents
            .iter()
            .any(|i| matches!(i, FrameIntent::NewSession))
    })
}

#[test]
fn home_page_has_its_title_and_main_region() {
    let rt = home(host(None));
    assert_eq!(find(&rt, "home-page").role, "main");
    let title = find(&rt, "home-page-title");
    assert_eq!(title.role, "heading");
    assert_eq!(title.level, Some(1));
    assert_ne!(title.label.unwrap_or_default().len(), 0);
    assert!(has(&rt, "home-page-description"));
    assert!(has(&rt, "home-columns") && has(&rt, "home-sessions-card"));
}

#[test]
fn home_new_session_is_reached_and_pressed_by_keyboard() {
    let mut rt = home(host(None));
    tab_to(&mut rt, "home-new-session");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(sent_new_session(&mut rt));
}

#[test]
fn home_session_row_opens_its_session_by_keyboard() {
    let h = host(None);
    let id = h.ids[1].clone();
    let mut rt = home(h);
    reach_row(&mut rt, &row_key(&id));
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(read(&mut rt, |h: &HomeHost| h.intents.iter().any(
        |i| matches!(i, FrameIntent::SelectSession(s) if *s == id)
    )));
}

#[test]
fn home_nothing_is_wider_than_its_card_or_the_window() {
    let rt = home(host(Some(0)));
    let all: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.rect[2] > 0.0)
        .collect();
    for e in &all {
        assert!(
            e.rect[0] + e.rect[2] <= WINDOW.0 + SLACK,
            "{:?} ends past the window: {:?}",
            e.key,
            e.rect
        );
    }
    let cards: Vec<_> = all
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.ends_with("-card")))
        .collect();
    assert!(!cards.is_empty(), "the sessions card is drawn");
    for card in cards {
        let edge = card.rect[0] + card.rect[2];
        for e in all
            .iter()
            .filter(|e| e.path.starts_with(&card.path) && e.path != card.path)
        {
            let right = e.rect[0] + e.rect[2];
            assert!(
                e.rect[0] >= card.rect[0] - SLACK && right <= edge + SLACK,
                "{:?} leaves {:?}: {:?} in {:?}",
                e.key,
                card.key,
                e.rect,
                card.rect
            );
        }
    }
}

#[test]
fn home_selected_session_reads_selected_and_focus_follows_tab() {
    let h = host(Some(0));
    let (first, second) = (row_key(&h.ids[0]), row_key(&h.ids[1]));
    let mut rt = home(h);
    assert!(find(&rt, &first).item_selected);
    assert!(!find(&rt, &second).item_selected);
    let tree = rt.accessibility_json();
    let node = keyed_node(&tree, &first).unwrap_or_else(|| panic!("no {first}"));
    assert!(has_state(node, "selected"), "{node:#}");
    reach_row(&mut rt, &second);
    assert!(find(&rt, &second).focused);
    assert!(!find(&rt, &first).focused);
}

#[test]
fn home_with_no_sessions_draws_the_designed_empty_state() {
    let mut rt = home(empty_host(SidebarModel::Empty(EmptyList::NoSessions), None));
    assert!(has(&rt, "sessions-empty"));
    assert!(has(&rt, "home-new-session"));
    assert!(
        !has(&rt, "home-empty-new-session"),
        "the empty state does not repeat the header's New session"
    );
    tab_to(&mut rt, "home-new-session");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(sent_new_session(&mut rt));
}

#[test]
fn home_with_failed_sessions_draws_the_failure_and_retries() {
    let rows = host(None).model;
    let mut rt = home(empty_host(rows, Some("The instance did not answer")));
    assert!(has(&rt, "sessions-failed"));
    let cause = find(&rt, "sessions-failed-cause");
    assert_eq!(cause.role, "status");
    assert!(cause.label.unwrap_or_default().contains("did not answer"));
    assert!(!has(&rt, "sessions-empty"));
    tab_to(&mut rt, "retry-sessions");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(read(&mut rt, |h: &HomeHost| h
        .intents
        .iter()
        .any(|i| matches!(i, FrameIntent::RetrySessions))));
}

#[test]
fn home_with_no_matches_draws_its_empty_line() {
    let rt = home(empty_host(SidebarModel::Empty(EmptyList::NoMatches), None));
    assert!(has(&rt, "sessions-no-matches"));
    assert!(!has(&rt, "sessions-empty"));
}

#[test]
fn home_rows_carry_what_the_model_holds_beside_the_title() {
    let mut h = host(None);
    if let SidebarModel::Rows(rows) = &mut h.model
        && let Some(SidebarRow::Session(first)) = rows.get_mut(1)
    {
        first.notice = Some(RowNotice::Failed);
    }
    let rt = home(h);
    assert!(
        has(&rt, "row-failed"),
        "a failed session says so on its row"
    );
}

#[test]
fn home_row_menu_button_pins_to_the_rows_trailing_edge_under_a_long_title() {
    let clock = IdClock::new();
    let id = SessionId::mint(&clock);
    let title = "Plan the migration of every customer workspace from the legacy billing service to the new ledger, with a rollback for each region and a note for support";
    let model = SidebarModel::Rows(vec![
        SidebarRow::Header(DayBucket::Today),
        entry(&id, title, false),
    ]);
    let mut h = empty_host(model, None);
    h.ids = vec![id.clone()];
    h.with_menu = true;
    let rt = home(h);
    let row = find(&rt, &row_key(&id));
    let button = find(&rt, &format!("session-menu-row-{}-button", id.as_ref()));
    let inset = tokens(BRAND, false).layout.space.xs;
    let content_right = row.rect[0] + row.rect[2] - inset;
    let button_right = button.rect[0] + button.rect[2];
    assert!(
        (button_right - content_right).abs() <= SLACK,
        "the menu button ends at {button_right}, the row's content at {content_right}"
    );
}
