//! Element-tree tests of the multiselect: an "all" default shows every
//! switch on with its note, unpicking one leaves "all" and picking it back
//! returns to it, Space toggles from the keyboard, and the empty, disabled and
//! invalid states.

use crate::locale::Locale;
use crate::mention_field::harness::{by_role, click, find, focused, has, key, runtime, tokens};
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El, Key, col};

use super::{MultiChoice, MultiSelect, Pick};

struct Page {
    days: Pick,
    all_default: bool,
    choices: usize,
    disabled: bool,
    error: Option<String>,
    class: SizeClass,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            days: Pick::All,
            all_default: true,
            choices: 3,
            disabled: false,
            error: None,
            class: SizeClass::Regular,
        }
    }
}

fn view(s: &Page, cx: &mut Cx<Page>) -> El {
    let t = tokens(cx);
    let choices = ["mon", "tue", "wed"]
        .iter()
        .take(s.choices)
        .map(|d| MultiChoice {
            value: (*d).to_owned(),
            label: d.to_uppercase(),
        })
        .collect();
    col().child(
        MultiSelect::new("days", "Days", choices)
            .all_default(s.all_default)
            .locale(Locale::En)
            .size_class(s.class)
            .disabled(s.disabled)
            .error(s.error.clone())
            .view(t, &s.days, |p: &mut Page, next| p.days = next),
    )
}

fn on(rt: &crate::theme::rune::Runtime<Page>, k: &str) -> bool {
    let tree = rt.accessibility_json();
    has(
        find(&tree, k).unwrap_or_else(|| panic!("no {k} in {tree:#}")),
        "checked",
    )
}

#[test]
fn an_all_default_shows_every_switch_on_and_says_so() {
    let rt = runtime(Page::default(), view);
    assert!(
        ["days-mon", "days-tue", "days-wed"]
            .iter()
            .all(|k| on(&rt, k))
    );
    let tree = rt.accessibility_json();
    assert!(find(&tree, "days-all").is_some());
    assert_eq!(
        by_role(&tree, "group")
            .and_then(|g| g.get("name"))
            .and_then(|n| n.as_str()),
        Some("Days")
    );
}

#[test]
fn unpicking_one_leaves_all_and_picking_it_back_returns() {
    let mut rt = runtime(Page::default(), view);
    click(&mut rt, "days-tue");
    assert_eq!(rt.state.days, Pick::Some(vec!["mon".into(), "wed".into()]));
    assert!(!on(&rt, "days-tue"));
    assert!(find(&rt.accessibility_json(), "days-all").is_none());
    click(&mut rt, "days-tue");
    assert_eq!(rt.state.days, Pick::All);
}

#[test]
fn space_toggles_the_focused_switch() {
    let mut rt = runtime(
        Page {
            all_default: false,
            days: Pick::Some(Vec::new()),
            ..Page::default()
        },
        view,
    );
    key(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("days-mon"));
    key(&mut rt, Key::Text(" ".into()));
    assert_eq!(rt.state.days, Pick::Some(vec!["mon".into()]));
}

#[test]
fn without_an_all_default_all_picks_nothing() {
    let rt = runtime(
        Page {
            all_default: false,
            ..Page::default()
        },
        view,
    );
    assert!(!on(&rt, "days-mon"));
    assert!(find(&rt.accessibility_json(), "days-all").is_none());
}

#[test]
fn empty_disabled_and_invalid_are_drawn() {
    let rt = runtime(
        Page {
            choices: 0,
            ..Page::default()
        },
        view,
    );
    assert!(find(&rt.accessibility_json(), "days-empty").is_some());
    let rt = runtime(
        Page {
            disabled: true,
            class: SizeClass::Compact,
            ..Page::default()
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert!(
        has(find(&tree, "days-mon").expect("mon"), "disabled"),
        "{tree:#}"
    );
    let rt = runtime(
        Page {
            error: Some("Pick at least one day".into()),
            ..Page::default()
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert!(by_role(&tree, "alert").is_some(), "{tree:#}");
}
