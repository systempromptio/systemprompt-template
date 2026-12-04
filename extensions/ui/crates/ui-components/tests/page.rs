//! Headless tree tests for the page scaffold: the column anchors to the
//! leading edge behind its gutter and stops at its measure, the header names
//! the page, cards part their rows with hairlines only between them, a
//! list and its detail collapse to one column where room is short, and the
//! states read to assistive technology as what they are.
#![cfg(test)]

use serde_json::Value;
use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page::{
    Empty, FORM_MEASURE, ListDetail, Measure, PAGE_MAX, Page, Place, Toolbar, fact_row, failed,
    gutter, loading, section_card,
};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::RowKind;
use systemprompt_ui_components::theme::rune::{Cx, El, ElementInfo, Env, Runtime, text};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_tour::probe::{field, keyed_node, scheme_tokens};

const WIDE: (f32, f32) = (1800.0, 900.0);
const NARROW: (f32, f32) = (390.0, 800.0);

fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

fn runtime(size: (f32, f32), view: fn(&(), &mut Cx<()>) -> El) -> Runtime<()> {
    let mut rt = Runtime::new((), view, size, Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

fn element(rt: &Runtime<()>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn has(rt: &Runtime<()>, key: &str) -> bool {
    rt.elements().iter().any(|e| e.key.as_deref() == Some(key))
}

fn node<'a>(v: &'a Value, key: &str) -> &'a Value {
    keyed_node(v, key).unwrap_or_else(|| panic!("no node {key} in {v:#}"))
}

fn rows(t: &Tokens) -> Vec<El> {
    (0..3)
        .map(|i| {
            fact_row(
                t,
                SizeClass::Regular,
                &format!("fact-{i}"),
                ("Name", "Value"),
            )
        })
        .collect()
}

fn page_view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    Page::new("models", "Models")
        .description("The models this instance offers.")
        .action(ButtonProps::new("add", "Add").view(t, |(): &mut ()| {}))
        .child(section_card(t, "keys", (Some("Keys"), None), rows(t)))
        .build(t)
}

fn form_view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    Page::new("form", "Account")
        .measure(Measure::Form)
        .child(section_card(t, "keys", (None, None), rows(t)))
        .build(t)
}

fn pane_view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    Page::new("pane", "Details")
        .place(Place::Pane)
        .child(text("body").key("body"))
        .build(t)
}

fn untitled_view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    Page::new("bare", "")
        .place(Place::Pane)
        .action(ButtonProps::new("add", "Add").view(t, |(): &mut ()| {}))
        .child(text("body").key("body"))
        .build(t)
}

#[test]
fn a_header_with_no_words_is_its_action_row_alone() {
    let rt = runtime(NARROW, untitled_view);
    assert!(!has(&rt, "bare-title"));
    let header = element(&rt, "bare-header").rect;
    let actions = element(&rt, "bare-actions").rect;
    assert!(
        (header[1] - actions[1]).abs() < 0.5 && (header[3] - actions[3]).abs() < 0.5,
        "the header {header:?} holds only its actions {actions:?}"
    );
}

#[test]
fn a_page_anchors_to_the_leading_edge_and_stops_at_its_measure() {
    let t = tokens();
    let rt = runtime(WIDE, page_view);
    let column = element(&rt, "models-column");
    assert!(
        (column.rect[0] - 0.0).abs() < 0.5,
        "leading edge: {:?}",
        column.rect
    );
    assert!(
        column.rect[2] <= PAGE_MAX + 0.5,
        "capped: {:?}",
        column.rect
    );
    let title = element(&rt, "models-title");
    let edge = gutter(t, Place::Centre, SizeClass::Regular);
    assert!(
        (title.rect[0] - edge).abs() < 0.5,
        "behind the gutter: {:?}",
        title.rect
    );
    let form = runtime(WIDE, form_view);
    assert!(element(&form, "form-column").rect[2] <= FORM_MEASURE + 0.5);
}

#[test]
fn the_header_names_the_page_as_its_one_heading() {
    let rt = runtime(WIDE, page_view);
    let tree = rt.accessibility_json();
    let title = node(&tree, "models-title");
    assert_eq!(field(title, "name"), Some("Models"), "{title:#}");
    assert_eq!(field(node(&tree, "models"), "name"), Some("Models"));
    assert!(has(&rt, "models-description"));
    assert!(has(&rt, "add"));
}

#[test]
fn a_card_parts_its_rows_with_hairlines_only_between_them() {
    let rt = runtime(WIDE, page_view);
    assert!(!has(&rt, "keys-rule-0"));
    assert!(has(&rt, "keys-rule-1"));
    assert!(has(&rt, "keys-rule-2"));
    assert!(!has(&rt, "keys-rule-3"));
}

#[test]
fn a_pane_tightens_the_gutter() {
    let t = tokens();
    let rt = runtime(WIDE, pane_view);
    let edge = gutter(t, Place::Pane, SizeClass::Regular);
    assert!(edge < gutter(t, Place::Centre, SizeClass::Regular));
    assert!((element(&rt, "pane-title").rect[0] - edge).abs() < 0.5);
}

fn split(compact: bool, open: bool) -> El {
    let t = tokens();
    let size = if compact {
        SizeClass::Compact
    } else {
        SizeClass::Regular
    };
    ListDetail::new("mail", text("rows").key("rows"))
        .detail(open.then(|| text("one").key("one")))
        .size_class(size)
        .build(t)
}

#[test]
fn a_list_and_its_detail_sit_side_by_side_at_a_desktop_size() {
    let rt = runtime(WIDE, |(), _| split(false, true));
    let list = element(&rt, "mail-list");
    let detail = element(&rt, "mail-detail");
    assert!(detail.rect[0] >= list.rect[0] + list.rect[2] - 0.5);
    assert!(detail.rect[2] > list.rect[2], "the detail grows");
}

#[test]
fn a_compact_list_and_detail_is_one_column() {
    let open = runtime(NARROW, |(), _| split(true, true));
    assert!(has(&open, "one") && !has(&open, "rows"));
    let closed = runtime(NARROW, |(), _| split(true, false));
    assert!(has(&closed, "rows") && !has(&closed, "one"));
}

fn states(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    let retry = ButtonProps::new("retry", "Retry").view(t, |(): &mut ()| {});
    Page::new("states", "States")
        .toolbar(Toolbar::new("bar").action(text("act").key("act")).build(t))
        .child(loading(t, "loading", (RowKind::Title, 3), Locale::En))
        .child(Empty::new("empty", "No runs", "Nothing ran yet.").build(t, SizeClass::Regular))
        .child(failed(
            t,
            ("failed", "Unavailable", "Timed out."),
            SizeClass::Regular,
            retry,
            Locale::En,
        ))
        .build(t)
}

#[test]
fn the_states_read_as_what_they_are() {
    let rt = runtime(WIDE, states);
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "bar"), "role"), Some("toolbar"));
    assert_eq!(field(node(&tree, "empty"), "name"), Some("No runs"));
    assert!(has(&rt, "retry"));
    assert!(has(&rt, "loading"));
}
