use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col};
use systemprompt_ui_components::theme::rune_kit::{Button, root};

use crate::{by_name, by_role, click, field, has_state, key, node, runtime, scheme_tokens};

#[derive(Default)]
struct State {
    open: bool,
    renamed: u32,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let trigger = Button::new("More")
        .on_press(|s: &mut State| s.open = !s.open)
        .build(&t.kit)
        .key("more");
    let mut layer = Vec::new();
    let menu = Menu::new("actions", "Session actions", trigger)
        .item(
            MenuItem::new("rename", "Rename")
                .shortcut("F2")
                .on_select(|s: &mut State| {
                    s.renamed += 1;
                    s.open = false;
                }),
        )
        .item(MenuItem::new("pin", "Pinned").checked(true))
        .separator("edit-sep")
        .item(
            MenuItem::new("delete", "Delete")
                .danger(true)
                .disabled(true),
        )
        .open(s.open)
        .on_close(|s: &mut State| s.open = false)
        .build(t, &mut layer);
    root(col().child(menu), layer)
}

#[test]
fn a_closed_menu_shows_a_collapsed_trigger() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    assert!(by_role(&tree, "menu").is_none());
    assert!(has_state(node(&tree, "more"), "collapsed"), "{tree:#}");
}

#[test]
fn an_open_menu_names_its_items_and_their_states() {
    let mut rt = runtime(
        State {
            open: true,
            ..State::default()
        },
        view,
    );
    let tree = rt.accessibility_json();
    let menu = by_role(&tree, "menu").expect("the open menu");
    assert_eq!(field(menu, "name"), Some("Session actions"), "{menu:#}");
    assert!(has_state(node(&tree, "more"), "expanded"));
    assert_eq!(
        field(by_name(&tree, "Rename").expect("rename"), "role"),
        Some("menu-item")
    );
    let pinned = by_name(&tree, "Pinned").expect("pinned");
    assert_eq!(field(pinned, "role"), Some("menu-item-check-box"));
    assert!(has_state(pinned, "checked"));
    assert!(has_state(
        by_name(&tree, "Delete").expect("delete"),
        "disabled"
    ));
    key(&mut rt, Key::Escape);
    assert!(!rt.state.open, "Escape closes");
}

#[test]
fn choosing_an_item_runs_it() {
    let mut rt = runtime(
        State {
            open: true,
            ..State::default()
        },
        view,
    );
    click(&mut rt, "rename");
    assert_eq!(rt.state.renamed, 1);
    assert!(!rt.state.open);
}

// An open menu draws a hairline edge of its own, so in the light scheme it
// does not rest on its shadow alone and melt into the card under it.
#[test]
fn an_open_menu_has_a_visible_edge() {
    let rt = runtime(
        State {
            open: true,
            ..State::default()
        },
        view,
    );
    let frame = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("actions-menu") && !e.exiting)
        .expect("the menu surface");
    assert!(frame.border_color.is_some(), "the menu has no edge");
}
