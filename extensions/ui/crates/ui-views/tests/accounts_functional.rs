use systemprompt_ui_views::accounts::{AccountsIntent, INSTANCES_KEY};
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Key, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::PageLoad;

use crate::accounts_host::{AccountsApp, page, view};
use crate::views_support::{BRAND, find, focused, has, press, read, run};

fn app(load: PageLoad) -> AccountsApp {
    let mut a = AccountsApp::new(BRAND, false, SizeClass::Regular);
    a.page = page(load);
    a
}

fn intents(rt: &mut Runtime<AccountsApp>) -> Vec<AccountsIntent> {
    read(rt, |a| a.intents.clone())
}

const WINDOW: (f32, f32) = (1000.0, 700.0);

fn is_card(key: &str) -> bool {
    key.ends_with("-card") || (key.starts_with("group-") && !key.ends_with("-rows"))
}

fn inside(els: &[ElementInfo], mut i: usize, card: usize) -> bool {
    while let Some(p) = els[i].parent {
        if p == card {
            return true;
        }
        i = p;
    }
    false
}

fn assert_fits<S: 'static>(rt: &Runtime<S>) {
    let els: Vec<ElementInfo> = rt.elements();
    let shown = |e: &ElementInfo| !e.exiting && e.rect[2] > 0.0;
    for e in els.iter().filter(|e| shown(e)) {
        let right = e.rect[0] + e.rect[2];
        assert!(right <= WINDOW.0 + 0.5, "{:?} ends at {right}", e.key);
    }
    for (c, card) in els.iter().enumerate() {
        let Some(key) = card.key.as_deref() else {
            continue;
        };
        if !is_card(key) || !shown(card) {
            continue;
        }
        let edge = card.rect[0] + card.rect[2] + 0.5;
        for (i, e) in els.iter().enumerate() {
            if shown(e) && inside(&els, i, c) {
                let right = e.rect[0] + e.rect[2];
                assert!(
                    right <= edge,
                    "{:?} ends at {right} past {key} at {edge}",
                    e.key
                );
            }
        }
    }
}

fn tab_to<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    for _ in 0..60 {
        if focused(rt).as_deref() == Some(key) {
            break;
        }
        press(rt, Key::Tab);
    }
    assert_eq!(focused(rt).as_deref(), Some(key));
}

#[test]
fn accounts_functional_title_and_main_region_are_present() {
    let rt = run(app(PageLoad::Ready), view, WINDOW, false);
    assert!(has(&rt, "instances-title"));
    assert_eq!(find(&rt, INSTANCES_KEY).role, "main");
    assert!(has(&rt, "instances-list"));
}

#[test]
fn accounts_functional_return_leaves_the_focused_add_button_to_space() {
    let mut rt = run(app(PageLoad::Ready), view, WINDOW, false);
    tab_to(&mut rt, "instances-add-open");
    press(&mut rt, Key::Enter);
    assert_eq!(intents(&mut rt), Vec::<AccountsIntent>::new());
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(intents(&mut rt), vec![AccountsIntent::OpenAdd]);
}

#[test]
fn accounts_functional_add_instance_answers_space_too() {
    let mut rt = run(app(PageLoad::Ready), view, WINDOW, false);
    tab_to(&mut rt, "instances-add-open");
    assert!(find(&rt, "instances-add-open").focused);
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(intents(&mut rt), vec![AccountsIntent::OpenAdd]);
}

#[test]
fn accounts_functional_nothing_runs_past_its_card_or_the_window() {
    for load in [PageLoad::Ready, PageLoad::Loading, PageLoad::Empty] {
        let rt = run(app(load), view, WINDOW, false);
        assert_fits(&rt);
    }
}

#[test]
fn accounts_functional_only_the_active_instance_reads_active() {
    let rt = run(app(PageLoad::Ready), view, WINDOW, false);
    assert!(has(&rt, "instance-a-active"));
    for other in ["b", "c", "d", "e", "f", "g", "h"] {
        assert!(has(&rt, &format!("instance-{other}")), "{other}");
        assert!(!has(&rt, &format!("instance-{other}-active")), "{other}");
    }
}

#[test]
fn accounts_functional_empty_draws_the_designed_empty_state() {
    let mut a = app(PageLoad::Ready);
    a.page.rows.clear();
    let rt = run(a, view, WINDOW, false);
    assert!(has(&rt, "instances-empty"));
    assert!(!has(&rt, "instances-list"));
    let rt = run(app(PageLoad::Empty), view, WINDOW, false);
    assert!(has(&rt, "instances-empty"));
}

#[test]
fn accounts_functional_a_failed_load_says_why_and_retries() {
    let mut rt = run(
        app(PageLoad::Failed {
            cause: "The accounts store did not answer".to_owned(),
        }),
        view,
        WINDOW,
        false,
    );
    assert!(has(&rt, "instances-failed"));
    assert!(!has(&rt, "instances-list"));
    assert_fits(&rt);
    tab_to(&mut rt, "instances-retry");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(intents(&mut rt), vec![AccountsIntent::Retry]);
}

// Why: each row shows one overflow button; the drag list's move menu is
// off and the row's own menu carries Move up and Move down where they apply.
#[test]
fn accounts_functional_a_row_has_one_overflow_menu_carrying_the_moves() {
    let rt = run(app(PageLoad::Ready), view, WINDOW, false);
    let els: Vec<ElementInfo> = rt.elements();
    assert!(
        !els.iter().any(|e| e
            .key
            .as_deref()
            .is_some_and(|k| k.starts_with("instances-list-move-"))),
        "the list draws no move menu of its own"
    );
    let mut a = app(PageLoad::Ready);
    let first = a.page.rows[0].id.clone();
    a.page.menu = Some(first.clone());
    let rt = run(a, view, WINDOW, false);
    let key = format!("instance-{}", first.as_str());
    assert!(has(&rt, &format!("{key}-more")));
    assert!(has(&rt, &format!("{key}-move-down")));
    assert!(
        !has(&rt, &format!("{key}-move-up")),
        "the first row cannot move up"
    );
}
