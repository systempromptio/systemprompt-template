//! Element-tree tests of the anchored popover: it opens at the spot it is
//! offered, a press outside closes an empty one and keeps a written one,
//! Escape always closes it, a written one stays put when a new spot is
//! offered, the send action waits for words, and a reader who may only view
//! sees the note in the field's place.

use crate::locale::Locale;
use crate::mention_field::harness::{
    by_role, click, find, focused, has, key, name, press_at, runtime, tokens, type_text,
};
use crate::theme::rune::{Cx, El, Key, TextEdit, col};
use crate::theme::rune_kit::root;

use super::{Access, Anchor, AnchoredPopover, AnchoredState};

#[derive(Default)]
struct Page {
    pop: AnchoredState,
    edit: TextEdit,
    read_only: bool,
    busy: bool,
    sent: u32,
}

const SPOT: Anchor = Anchor {
    x: 40.0,
    y: 60.0,
    w: 120.0,
    h: 18.0,
};

fn view(s: &Page, cx: &mut Cx<Page>) -> El {
    let t = tokens(cx);
    let mut layer = Vec::new();
    let access = Access {
        state: |p: &mut Page| &mut p.pop,
        edit: |p: &mut Page| &mut p.edit,
    };
    AnchoredPopover::new("comment", access)
        .locale(if s.read_only { Locale::Nl } else { Locale::En })
        .editable(!s.read_only)
        .busy(s.busy)
        .on_send(|p: &mut Page| p.sent += 1)
        .build(t, &s.pop, &s.edit, &mut layer);
    root(col(), layer)
}

fn opened() -> Page {
    let mut page = Page::default();
    page.pop.offer(SPOT);
    page
}

fn open(rt: &crate::theme::rune::Runtime<Page>) -> bool {
    by_role(&rt.accessibility_json(), "dialog").is_some()
}

#[test]
fn nothing_shows_until_a_spot_is_offered() {
    let rt = runtime(Page::default(), view);
    assert!(!open(&rt));
}

#[test]
fn an_offered_spot_opens_a_named_popover_with_its_field_focused() {
    let rt = runtime(opened(), view);
    let tree = rt.accessibility_json();
    assert_eq!(by_role(&tree, "dialog").map(name), Some("New comment"));
    assert_eq!(focused(&rt).as_deref(), Some("input"));
    let (_, y) = rt.find("comment-content").expect("the surface is laid out");
    assert!(y > SPOT.y + SPOT.h, "it sits under its spot");
}

#[test]
fn a_press_outside_closes_an_empty_popover() {
    let mut rt = runtime(opened(), view);
    press_at(&mut rt, 700.0, 520.0);
    assert!(!open(&rt));
    assert_eq!(rt.state.pop.spot(), None);
}

#[test]
fn a_written_popover_stays_on_an_outside_press_and_a_new_spot() {
    let mut rt = runtime(opened(), view);
    type_text(&mut rt, "Looks good");
    assert_eq!(rt.state.pop.draft(), "Looks good");
    press_at(&mut rt, 700.0, 520.0);
    assert!(open(&rt), "a written note is kept");
    rt.state.pop.offer(Anchor { x: 300.0, ..SPOT });
    assert_eq!(rt.state.pop.spot(), Some(SPOT));
}

#[test]
fn escape_always_closes_and_drops_the_note() {
    let mut rt = runtime(opened(), view);
    type_text(&mut rt, "Draft");
    key(&mut rt, Key::Escape);
    assert!(!open(&rt));
    assert_eq!(rt.state.edit.text, "");
}

#[test]
fn send_waits_for_words_then_runs_and_shows_busy() {
    let mut rt = runtime(opened(), view);
    let tree = rt.accessibility_json();
    assert!(has(find(&tree, "comment-send").expect("send"), "disabled"));
    type_text(&mut rt, "Ship it");
    click(&mut rt, "comment-send");
    assert_eq!(rt.state.sent, 1);
    let rt = runtime(
        Page {
            busy: true,
            ..opened()
        },
        view,
    );
    let tree = rt.accessibility_json();
    let send = find(&tree, "comment-send").expect("send");
    assert!(has(send, "busy") || has(send, "disabled"), "{send:#}");
}

#[test]
fn a_reader_who_may_only_view_sees_the_note_and_no_field() {
    let rt = runtime(
        Page {
            read_only: true,
            ..opened()
        },
        view,
    );
    let tree = rt.accessibility_json();
    assert!(find(&tree, "comment-field-input").is_none());
    assert!(find(&tree, "comment-send").is_none());
    let note = find(&tree, "comment-note").expect("the note");
    assert!(note.to_string().contains("niet schrijven"), "{note:#}");
    assert_eq!(by_role(&tree, "dialog").map(name), Some("Nieuwe opmerking"));
}
